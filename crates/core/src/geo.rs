//! Validated coordinates and distances on the sphere.
//!
//! All trigonometry uses `libm` so native and wasm32 builds produce identical bits
//! (ADR-0012).

use std::fmt;

/// Mean Earth radius in metres (IUGG R1).
pub const EARTH_RADIUS_M: f64 = 6_371_008.8;

/// A WGS84 coordinate. Construct with [`LatLon::new`]; the fields are always finite
/// and in range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatLon {
    lat: f64,
    lon: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GeoError {
    /// Latitude not finite or outside [-90, 90].
    InvalidLatitude(f64),
    /// Longitude not finite or outside [-180, 180].
    InvalidLongitude(f64),
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeoError::InvalidLatitude(v) => write!(f, "invalid latitude {v} (expected -90..=90)"),
            GeoError::InvalidLongitude(v) => {
                write!(f, "invalid longitude {v} (expected -180..=180)")
            }
        }
    }
}

impl std::error::Error for GeoError {}

impl LatLon {
    pub fn new(lat: f64, lon: f64) -> Result<Self, GeoError> {
        // `contains` is false for NaN, so NaN and infinities are rejected here too.
        if !(-90.0..=90.0).contains(&lat) {
            return Err(GeoError::InvalidLatitude(lat));
        }
        if !(-180.0..=180.0).contains(&lon) {
            return Err(GeoError::InvalidLongitude(lon));
        }
        Ok(Self { lat, lon })
    }

    pub fn lat(self) -> f64 {
        self.lat
    }

    pub fn lon(self) -> f64 {
        self.lon
    }
}

/// Great-circle distance in metres (haversine).
pub fn haversine_m(a: LatLon, b: LatLon) -> f64 {
    let (lat1, lat2) = (a.lat.to_radians(), b.lat.to_radians());
    let dlat = lat2 - lat1;
    let dlon = (b.lon - a.lon).to_radians();
    let s_lat = libm::sin(dlat / 2.0);
    let s_lon = libm::sin(dlon / 2.0);
    let h = s_lat * s_lat + libm::cos(lat1) * libm::cos(lat2) * s_lon * s_lon;
    2.0 * EARTH_RADIUS_M * libm::asin(libm::sqrt(h.clamp(0.0, 1.0)))
}

/// Length in metres of a polyline.
pub fn polyline_length_m(points: &[LatLon]) -> f64 {
    points.windows(2).map(|w| haversine_m(w[0], w[1])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(lat: f64, lon: f64) -> LatLon {
        LatLon::new(lat, lon).unwrap()
    }

    #[test]
    fn rejects_invalid_coordinates() {
        for (lat, lon) in [
            (f64::NAN, 0.0),
            (0.0, f64::NAN),
            (90.000_001, 0.0),
            (-91.0, 0.0),
            (0.0, 180.5),
            (0.0, -181.0),
            (f64::INFINITY, 0.0),
            (0.0, f64::NEG_INFINITY),
        ] {
            assert!(LatLon::new(lat, lon).is_err(), "accepted ({lat}, {lon})");
        }
    }

    #[test]
    fn accepts_boundaries() {
        for (lat, lon) in [(90.0, 180.0), (-90.0, -180.0), (0.0, 0.0)] {
            assert!(LatLon::new(lat, lon).is_ok());
        }
    }

    #[test]
    fn one_degree_of_latitude() {
        // π/180 · R = 111 195.08 m
        let d = haversine_m(p(0.0, 0.0), p(1.0, 0.0));
        assert!((d - 111_195.08).abs() < 0.01, "{d}");
    }

    #[test]
    fn haversine_is_symmetric_and_zero_on_identity() {
        let (a, b) = (p(41.3851, 2.1734), p(41.4225, 2.1180));
        assert_eq!(haversine_m(a, b), haversine_m(b, a));
        assert_eq!(haversine_m(a, a), 0.0);
        // Barcelona centre to Tibidabo area: ~6.3 km by straight line.
        assert!((6_000.0..6_600.0).contains(&haversine_m(a, b)));
    }
}
