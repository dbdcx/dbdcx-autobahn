//! Table functions that read the services of the roads. The API has one answer per road and service, so without a road
//! there is a request for each.

use std::marker::PhantomData;

use dbdcx::Error;
use dbdcx::arrow_buffer::Buffer;
use dbdcx::functions::{Description, Function, HostContext, Metadata, RunContext, TableWork, Unit, Worker};
use dbdcx::runtime::logging::Level;
use futures::{StreamExt, stream};
use serde_json::{Value, json};

use crate::geometry;
use crate::http::{self, log, percent_encode};
use crate::value::{self, BatchBuilder, Cell, Column, Type};

const URL: &str = "https://verkehr.autobahn.de/o/autobahn/";
/// Requests at a time, at most
const READ_AHEAD: usize = 4;
/// The path of the column with the road
pub const ROAD: &str = "";

/// What a function reads for each road.
pub trait Service: 'static {
    /// The name of the service in URLs, and of the list in its answer
    const NAME: &'static str;
    const COLUMNS: &'static [Column];
}

pub struct Read<S>(PhantomData<S>);

impl<S: Service> Function for Read<S> {
    /// The columns are known, so planning needs no requests.
    async fn describe_call(call: &Metadata, _: &HostContext) -> Result<Description, Error> {
        road(call)?;
        Ok(Description {
            progress: Unit::Rows,
            ..Description::from_schema(&value::schema(S::COLUMNS))?
        })
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        let work = TableWork::new(read::<S>).constant_state(call.bytes());
        cx.yield_work(work.produces_output()).await?;
        Ok(())
    }
}

/// The road, in the spelling of the API: `A1`.
fn road(call: &Metadata) -> Result<Option<String>, Error> {
    call.optional_string_argument(0)?
        .map(|road| spelling(&road))
        .transpose()
}

fn spelling(road: &str) -> Result<String, Error> {
    let compact: String = road.split_whitespace().collect();
    match compact.strip_prefix(['A', 'a']) {
        Some(number) if number.starts_with(|c: char| c.is_ascii_digit()) => Ok(format!("A{number}")),
        _ => Err(Error::new(format!("road must be a road like A1, not '{road}'"))),
    }
}

/// The list with a name in an answer.
fn list(body: &[u8], name: &str) -> Result<Vec<Value>, Error> {
    let answer: Option<Value> = serde_json::from_slice(body).ok();
    match answer.and_then(|mut answer| answer.get_mut(name).map(Value::take)) {
        Some(Value::Array(records)) => Ok(records),
        _ => Err(Error::new(format!("the answer has no {name}: {}", http::excerpt(body)))),
    }
}

async fn roads(host: HostContext) -> Result<Vec<String>, Error> {
    let roads = list(&http::get(host, URL).await?, "roads")?;
    let name = |road: &Value| road.as_str().map(|road| road.trim().to_owned());
    Ok(roads.iter().filter_map(name).collect())
}

async fn read<S: Service>(call: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let host = worker.host();
    let roads = match road(&Metadata::parse(call.to_vec())?)? {
        Some(road) => vec![road],
        None => roads(host).await?,
    };
    let mut answers = stream::iter(roads)
        .map(|road| async move {
            let url = format!("{URL}{}/services/{}", percent_encode(&road), S::NAME);
            (road, http::get(host, &url).await)
        })
        .buffered(READ_AHEAD);
    let mut batch = BatchBuilder::new(S::COLUMNS);
    let mut rows = 0;
    while let Some((road, body)) = answers.next().await {
        let records = list(&body?, S::NAME)?;
        rows += records.len();
        for record in &records {
            batch.add(cells(&road, record, S::COLUMNS));
            if batch.is_full() {
                batch.emit(worker).await?;
            }
        }
        batch.emit(worker).await?;
    }
    log(Level::Trace, "read", json!({"rows": rows}));
    Ok(Vec::new())
}

/// The values of a record, in the order of the columns.
fn cells<'a>(road: &'a str, record: &'a Value, columns: &[Column]) -> Vec<Cell<'a>> {
    let value = |(_, path, kind): &Column| {
        if *path == ROAD {
            return Some(road.into());
        }
        let value = record.pointer(path)?;
        match (kind, value) {
            (_, Value::Null) => None,
            (Type::Geometry, geometry) => geometry::from_geojson(&geometry.to_string()).map(Into::into),
            (_, Value::String(text)) => Some(text.trim().into()),
            // The lines of a text
            (Type::Varchar, Value::Array(lines)) => {
                let lines: Vec<_> = lines.iter().filter_map(Value::as_str).collect();
                Some(lines.join("\n").into())
            }
            (_, value) => Some(value.to_string().into()),
        }
    };
    columns.iter().map(value).collect()
}

/// The roads of the API.
pub struct ReadRoads;

const ROADS: &[Column] = &[("road", ROAD, Type::Varchar)];

impl Function for ReadRoads {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Description::from_schema(&value::schema(ROADS))
    }

    async fn run(call: &Metadata, cx: &mut RunContext) -> Result<(), Error> {
        let work = TableWork::new(read_roads).constant_state(call.bytes());
        cx.yield_work(work.produces_output()).await?;
        Ok(())
    }
}

async fn read_roads(_: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let mut batch = BatchBuilder::new(ROADS);
    for road in roads(worker.host()).await? {
        batch.add([Some(road.into())]);
    }
    batch.emit(worker).await?;
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roads_have_one_spelling() {
        for road in ["A1", "a1", " A 1"] {
            assert_eq!(spelling(road).unwrap(), "A1");
        }
        assert_eq!(spelling("A64a").unwrap(), "A64a");
        for road in ["", "1", "B1", "A", "Axel"] {
            assert!(spelling(road).is_err(), "{road}");
        }
    }

    #[test]
    fn values_are_texts() {
        let record = json!({"a": " x ", "b": ["1", "", "2"], "c": {"d": 1.5}, "e": null,
            "g": {"type": "Point", "coordinates": [1, 2]}});
        let columns = [
            ("road", ROAD, Type::Varchar),
            ("a", "/a", Type::Varchar),
            ("b", "/b", Type::Varchar),
            ("d", "/c/d", Type::Varchar),
            ("e", "/e", Type::Varchar),
            ("f", "/f", Type::Varchar),
            ("g", "/g", Type::Geometry),
        ];
        let expected = [
            Some("A1"),
            Some("x"),
            Some("1\n\n2"),
            Some("1.5"),
            None,
            None,
            Some("POINT (1 2)"),
        ];
        let cells = cells("A1", &record, &columns);
        assert_eq!(cells.iter().map(|cell| cell.as_deref()).collect::<Vec<_>>(), expected);
    }

    #[test]
    fn answers_have_a_list() {
        assert_eq!(list(br#"{"warning": [{}, {}]}"#, "warning").unwrap().len(), 2);
        let message = list(b"{}", "warning").unwrap_err().0;
        assert_eq!(message, "the answer has no warning: {}");
    }
}
