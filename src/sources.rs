//! The functions: the services that they read, and their columns.

use crate::services::{ROAD, Service};
use crate::value::{Column, Type};

/// Roadworks, now and planned
pub struct Roadworks;

impl Service for Roadworks {
    const NAME: &'static str = "roadworks";
    const COLUMNS: &'static [Column] = &[
        ("road", ROAD, Type::Varchar),
        ("id", "/identifier", Type::Varchar),
        ("title", "/title", Type::Varchar),
        ("subtitle", "/subtitle", Type::Varchar),
        ("description", "/description", Type::Varchar),
        ("type", "/display_type", Type::Varchar),
        ("is_blocked", "/isBlocked", Type::Boolean),
        ("is_future", "/future", Type::Boolean),
        ("start", "/startTimestamp", Type::Timestamp),
        ("impact", "/impact", Type::Json),
        ("latitude", "/coordinate/lat", Type::Double),
        ("longitude", "/coordinate/long", Type::Double),
        ("geometry", "/geometry", Type::Geometry),
    ];
}

/// Traffic warnings, such as jams
pub struct Warnings;

impl Service for Warnings {
    const NAME: &'static str = "warning";
    const COLUMNS: &'static [Column] = &[
        ("road", ROAD, Type::Varchar),
        ("id", "/identifier", Type::Varchar),
        ("title", "/title", Type::Varchar),
        ("subtitle", "/subtitle", Type::Varchar),
        ("description", "/description", Type::Varchar),
        ("type", "/display_type", Type::Varchar),
        ("is_blocked", "/isBlocked", Type::Boolean),
        ("is_future", "/future", Type::Boolean),
        ("start", "/startTimestamp", Type::Timestamp),
        ("traffic", "/abnormalTrafficType", Type::Varchar),
        ("delay", "/delayTimeValue", Type::BigInt),
        ("average_speed", "/averageSpeed", Type::Double),
        ("source", "/source", Type::Varchar),
        ("latitude", "/coordinate/lat", Type::Double),
        ("longitude", "/coordinate/long", Type::Double),
        ("geometry", "/geometry", Type::Geometry),
    ];
}

/// Closures of roads, entries and exits
pub struct Closures;

impl Service for Closures {
    const NAME: &'static str = "closure";
    const COLUMNS: &'static [Column] = &[
        ("road", ROAD, Type::Varchar),
        ("id", "/identifier", Type::Varchar),
        ("title", "/title", Type::Varchar),
        ("subtitle", "/subtitle", Type::Varchar),
        ("description", "/description", Type::Varchar),
        ("type", "/display_type", Type::Varchar),
        ("is_blocked", "/isBlocked", Type::Boolean),
        ("is_future", "/future", Type::Boolean),
        ("start", "/startTimestamp", Type::Timestamp),
        ("impact", "/impact", Type::Json),
        ("latitude", "/coordinate/lat", Type::Double),
        ("longitude", "/coordinate/long", Type::Double),
        ("geometry", "/geometry", Type::Geometry),
    ];
}

/// Charging stations at the motorways
pub struct ChargingStations;

impl Service for ChargingStations {
    const NAME: &'static str = "electric_charging_station";
    const COLUMNS: &'static [Column] = &[
        ("road", ROAD, Type::Varchar),
        ("id", "/identifier", Type::Varchar),
        ("title", "/title", Type::Varchar),
        ("subtitle", "/subtitle", Type::Varchar),
        ("description", "/description", Type::Varchar),
        ("type", "/display_type", Type::Varchar),
        ("is_future", "/future", Type::Boolean),
        ("latitude", "/coordinate/lat", Type::Double),
        ("longitude", "/coordinate/long", Type::Double),
    ];
}

/// Parking for lorries at the motorways
pub struct LorryParks;

impl Service for LorryParks {
    const NAME: &'static str = "parking_lorry";
    const COLUMNS: &'static [Column] = &[
        ("road", ROAD, Type::Varchar),
        ("id", "/identifier", Type::Varchar),
        ("title", "/title", Type::Varchar),
        ("subtitle", "/subtitle", Type::Varchar),
        ("description", "/description", Type::Varchar),
        ("facilities", "/lorryParkingFeatureIcons", Type::Json),
        ("latitude", "/coordinate/lat", Type::Double),
        ("longitude", "/coordinate/long", Type::Double),
    ];
}
