//! Autobahn: Roadworks and Traffic in Germany. sources.rs has the services that the functions read and their
//! columns, and services.rs their implementation.

mod geometry;
mod http;
mod services;
mod sources;
mod time;
mod value;

use services::Read;

dbdcx::export! {
    table "autobahn_roadworks" => Read<sources::Roadworks>,
    table "autobahn_warnings" => Read<sources::Warnings>,
    table "autobahn_closures" => Read<sources::Closures>,
    table "autobahn_charging_stations" => Read<sources::ChargingStations>,
    table "autobahn_lorry_parks" => Read<sources::LorryParks>,
    table "autobahn_roads" => services::ReadRoads,
}
