# autobahn

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The roadworks, closures, traffic warnings, charging
stations and lorry parks on the German motorways, from Die Autobahn GmbH des Bundes.

| Function | |
| --- | --- |
| [`autobahn_roadworks`](#autobahn_roadworks) | Roadworks, now and planned |
| [`autobahn_warnings`](#autobahn_warnings) | Traffic warnings, such as jams |
| [`autobahn_closures`](#autobahn_closures) | Closures of roads, entries and exits |
| [`autobahn_charging_stations`](#autobahn_charging_stations) | Charging stations at the motorways |
| [`autobahn_lorry_parks`](#autobahn_lorry_parks) | Parking for lorries at the motorways |
| [`autobahn_roads`](#autobahn_roads) | The motorways |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://verkehr.autobahn.de`. The source allows requests from other
origins (CORS), so browsers can read it, and needs no key.

## Functions

### autobahn_roadworks

`autobahn_roadworks(road => …)`: Roadworks, now and planned.

```sql
SELECT * FROM autobahn_roadworks('A1') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `road` | varchar | all roads | the road, e.g. A1 |

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |
| `id` | varchar | Id. |
| `title` | varchar | The road and the place, in German. |
| `subtitle` | varchar | The direction or the place, in German. |
| `description` | varchar | Description with lines, in German. It also has the times. |
| `type` | varchar | Type, as the source has it. |
| `is_blocked` | boolean | Whether the road is blocked. |
| `is_future` | boolean | Whether it is still to come. |
| `start` | timestamp with time zone | When it begins. |
| `impact` | json | The exits before and after, and the signs over the lanes. |
| `latitude` | double | Latitude (WGS84). |
| `longitude` | double | Longitude (WGS84). |
| `geometry` | varchar | The section of the road as WKT, longitude and latitude (WGS84). |

### autobahn_warnings

`autobahn_warnings(road => …)`: Traffic warnings, such as jams.

```sql
SELECT * FROM autobahn_warnings('A1') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `road` | varchar | all roads | the road, e.g. A1 |

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |
| `id` | varchar | Id. |
| `title` | varchar | The road and the place, in German. |
| `subtitle` | varchar | The direction or the place, in German. |
| `description` | varchar | Description with lines, in German. It also has the times. |
| `type` | varchar | Type, as the source has it. |
| `is_blocked` | boolean | Whether the road is blocked. |
| `is_future` | boolean | Whether it is still to come. |
| `start` | timestamp with time zone | When it begins. |
| `traffic` | varchar | Kind of traffic, e.g. SLOW_TRAFFIC. |
| `delay` | bigint | Delay, minutes. |
| `average_speed` | double | Average speed, km/h. |
| `source` | varchar | Source of the warning. |
| `latitude` | double | Latitude (WGS84). |
| `longitude` | double | Longitude (WGS84). |
| `geometry` | varchar | The section of the road as WKT, longitude and latitude (WGS84). |

### autobahn_closures

`autobahn_closures(road => …)`: Closures of roads, entries and exits.

```sql
SELECT * FROM autobahn_closures('A1') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `road` | varchar | all roads | the road, e.g. A1 |

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |
| `id` | varchar | Id. |
| `title` | varchar | The road and the place, in German. |
| `subtitle` | varchar | The direction or the place, in German. |
| `description` | varchar | Description with lines, in German. It also has the times. |
| `type` | varchar | Type, as the source has it. |
| `is_blocked` | boolean | Whether the road is blocked. |
| `is_future` | boolean | Whether it is still to come. |
| `start` | timestamp with time zone | When it begins. |
| `impact` | json | The exits before and after, and the signs over the lanes. |
| `latitude` | double | Latitude (WGS84). |
| `longitude` | double | Longitude (WGS84). |
| `geometry` | varchar | The section of the road as WKT, longitude and latitude (WGS84). |

### autobahn_charging_stations

`autobahn_charging_stations(road => …)`: Charging stations at the motorways.

```sql
SELECT * FROM autobahn_charging_stations('A1') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `road` | varchar | all roads | the road, e.g. A1 |

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |
| `id` | varchar | Id. |
| `title` | varchar | The road and the place, in German. |
| `subtitle` | varchar | The direction or the place, in German. |
| `description` | varchar | Description with lines, in German. It also has the times. |
| `type` | varchar | Type, as the source has it. |
| `is_future` | boolean | Whether it is still to come. |
| `latitude` | double | Latitude (WGS84). |
| `longitude` | double | Longitude (WGS84). |

### autobahn_lorry_parks

`autobahn_lorry_parks(road => …)`: Parking for lorries at the motorways.

```sql
SELECT * FROM autobahn_lorry_parks('A1') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `road` | varchar | all roads | the road, e.g. A1 |

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |
| `id` | varchar | Id. |
| `title` | varchar | The road and the place, in German. |
| `subtitle` | varchar | The direction or the place, in German. |
| `description` | varchar | Description with lines, in German. It also has the times. |
| `facilities` | json | What there is, with descriptions in German. |
| `latitude` | double | Latitude (WGS84). |
| `longitude` | double | Longitude (WGS84). |

### autobahn_roads

`autobahn_roads()`: The motorways.

```sql
SELECT * FROM autobahn_roads() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `road` | varchar | The road, e.g. A1. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

The API has one answer per road. With a road, one request is sent. Without, the list of the roads is read first and
then an answer for each of the more than 100 roads, up to 4 at a time; a `LIMIT` ends that early.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:autobahn` builds `bazel-bin/autobahn.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The data:

| Source | License | Attribution |
| --- | --- | --- |
| [Die Autobahn GmbH des Bundes](https://www.autobahn.de/) | Not checked: the API does not state one | Die Autobahn GmbH des Bundes |
