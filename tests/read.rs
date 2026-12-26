//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type, TimestampMicrosecondType};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL. Dates are days since 1970, and times microseconds.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                return "NULL".to_owned();
            }
            match column.data_type() {
                DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Boolean => column.as_boolean().value(row).to_string(),
                DataType::Timestamp(_, _) => column.as_primitive::<TimestampMicrosecondType>().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_autobahn_roadworks() {
    reads(
        "autobahn_roadworks",
        [text("A3")],
        "https://verkehr.autobahn.de/o/autobahn/A3/services/roadworks",
        "autobahn_roadworks.json",
        &[
            ("road", &["A3", "A3"]),
            (
                "id",
                &[
                    "2025-022818--vi-bs.2026-12-10_00-00-00-000.devi-zus.2026-06-01_00-00-00-000.de9",
                    "2023-000426--vi-bs.2026-12-13_00-00-00-000.devi-bs.2023-08-01_00-00-00-000.de3",
                ],
            ),
            ("title", &["A3 | Isarblick - Deggendorf", "A3 | Nürnberg - Brunn"]),
            ("subtitle", &["Passau -> Nürnberg", "Halle/Leipzig -> Nürnberg"]),
            ("type", &["ROADWORKS", "ROADWORKS"]),
            ("is_blocked", &["false", "false"]),
            ("is_future", &["false", "false"]),
            ("start", &["1796857200000000", "1797116400000000"]),
            ("latitude", &["48.806578665452065", "49.45771265942274"]),
            ("longitude", &["12.975475342235223", "11.242888409563156"]),
        ],
    );
}

#[test]
fn reads_autobahn_warnings() {
    reads(
        "autobahn_warnings",
        [text("A3")],
        "https://verkehr.autobahn.de/o/autobahn/A3/services/warning",
        "autobahn_warnings.json",
        &[
            ("road", &["A3", "A3"]),
            (
                "id",
                &[
                    "NLW_2026_004444--vi-hind.2026-12-26_08-28-00-994.de0",
                    "NLW_2026_002954--vi-hind.2026-12-26_08-31-01-045.de0",
                ],
            ),
            ("title", &["A3 | Johannespfad - Raunheim", "A3 | Limburg-Süd - Idstein"]),
            ("subtitle", &["Köln -> Frankfurt", "Köln -> Frankfurt"]),
            ("type", &["WARNING", "WARNING"]),
            ("is_blocked", &["false", "false"]),
            ("is_future", &["false", "false"]),
            ("start", &["1798133940000000", "1788957780000000"]),
            ("traffic", &["NULL", "NULL"]),
            ("delay", &["NULL", "NULL"]),
            ("average_speed", &["NULL", "NULL"]),
            ("source", &["eva", "eva"]),
            ("latitude", &["50.04136086689227", "50.376313445929085"]),
            ("longitude", &["8.416494088676426", "8.095970966993105"]),
        ],
    );
}

#[test]
fn reads_autobahn_closures() {
    reads(
        "autobahn_closures",
        [text("A3")],
        "https://verkehr.autobahn.de/o/autobahn/A3/services/closure",
        "autobahn_closures.json",
        &[
            ("road", &["A3", "A3"]),
            (
                "id",
                &[
                    "2023-000845--vi-fbm.2027-01-04_21-00-00-000.devi-zus.2024-06-03_20-00-00-000.f_182.de252",
                    "2026-065180--vi-fbm.2027-01-06_07-30-00-000.devi-zus.2027-01-06_07-30-00-000.de5",
                ],
            ),
            ("title", &["BW AK Gremberg", "A3 Arbeiten an Schutzeinrichtungen"]),
            (
                "subtitle",
                &[
                    "AD Köln-Heumar (aus Richtung Königsforst) auf die A4 (in Richtung AK Köln-Gremberg)",
                    "Oberhausen -> Arnheim",
                ],
            ),
            ("type", &["CLOSURE_ENTRY_EXIT", "CLOSURE_ENTRY_EXIT"]),
            ("is_blocked", &["false", "false"]),
            ("is_future", &["true", "true"]),
            ("start", &["NULL", "NULL"]),
            ("latitude", &["50.919128533671376", "51.8631903130845"]),
            ("longitude", &["7.078014935355472", "6.243953642876922"]),
        ],
    );
}

#[test]
fn reads_autobahn_charging_stations() {
    reads(
        "autobahn_charging_stations",
        [text("A3")],
        "https://verkehr.autobahn.de/o/autobahn/A3/services/electric_charging_station",
        "autobahn_charging_stations.json",
        &[
            ("road", &["A3", "A3"]),
            ("id", &["30256", "30255"]),
            (
                "title",
                &["A3 | Arnheim | Logebachtal (Ost)", "A3 | Arnheim | Helderloh"],
            ),
            ("subtitle", &["Schnellladeeinrichtung", "Schnellladeeinrichtung"]),
            (
                "type",
                &["STRONG_ELECTRIC_CHARGING_STATION", "STRONG_ELECTRIC_CHARGING_STATION"],
            ),
            ("is_future", &["false", "false"]),
            ("latitude", &["50.675099", "51.782097"]),
            ("longitude", &["7.296315", "6.50722"]),
        ],
    );
}

#[test]
fn reads_autobahn_lorry_parks() {
    reads(
        "autobahn_lorry_parks",
        [text("A3")],
        "https://verkehr.autobahn.de/o/autobahn/A3/services/parking_lorry",
        "autobahn_lorry_parks.json",
        &[
            ("road", &["A3", "A3"]),
            ("id", &["DE-NW-000090", "DE-RP-000019"]),
            ("title", &["A3 | Linz", "A3 | Linz"]),
            ("subtitle", &["Knauheide", "Fernthal"]),
            (
                "description",
                &[
                    "PKW Stellplätze: 75\nLKW Stellplätze: 42",
                    "PKW Stellplätze: 175\nLKW Stellplätze: 36",
                ],
            ),
            ("latitude", &["51.897773", "50.598714"]),
            ("longitude", &["6.165202", "7.434486"]),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("autobahn_roadworks.json")),
    });
    run("autobahn_roadworks", [text("A3")], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("autobahn_roadworks", [text("A3")], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("autobahn_roadworks", [text("A3")], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}

#[test]
fn without_a_road_all_are_read() {
    let source = Source::new(|request, _| match request.url.rsplit_once("/o/autobahn/").unwrap().1 {
        "" => respond(200, r#"{"roads": ["A1", "A2 ", "A64a"]}"#),
        path => respond(200, format!(r#"{{"warning": [{{"title": "{path}"}}]}}"#)),
    });
    let output = run("autobahn_warnings", [], &source).unwrap();
    assert_eq!(column(&output, "road"), ["A1", "A2", "A64a"]);
    let titles = ["A1/services/warning", "A2/services/warning", "A64a/services/warning"];
    assert_eq!(column(&output, "title"), titles);
    assert_eq!(source.requests.borrow().len(), 4);
}

#[test]
fn a_road_has_a_letter_and_a_number() {
    let source = Source::new(|_, _| respond(200, r#"{"warning": []}"#));
    assert_eq!(
        error("autobahn_warnings", [text("B 1")], &source),
        "road must be a road like A1, not 'B 1'"
    );
    assert!(source.requests.borrow().is_empty());
    run("autobahn_warnings", [text("a 1")], &source).unwrap();
    assert!(source.requests.borrow()[0].url.ends_with("/A1/services/warning"));
}

#[test]
fn lists_the_roads() {
    let source = Source::new(|_, _| respond(200, r#"{"roads": ["A1", "A2 "]}"#));
    assert_eq!(
        column(&run("autobahn_roads", [], &source).unwrap(), "road"),
        ["A1", "A2"]
    );
}
