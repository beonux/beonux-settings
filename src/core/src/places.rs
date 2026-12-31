//! Places on the map, from the service that also gives the weather.

use crate::json::{self, Value};

/// Where names of places are looked up, in English or in the `other` language. The desktop asks the same service.
pub fn service(other: bool) -> &'static str {
    if other {
        "https://geocoding-api.open-meteo.com/v1/search?count=8&language=fr&format=json"
    } else {
        "https://geocoding-api.open-meteo.com/v1/search?count=8&language=en&format=json"
    }
}

/// One place.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Its name.
    pub name: String,
    /// Its name with the region and the country, to tell two of them apart.
    pub full: String,
    /// Degrees north.
    pub latitude: f64,
    /// Degrees east.
    pub longitude: f64,
}

impl Place {
    /// The words the desktop reads.
    pub fn request(&self) -> String {
        format!("{},{},{}", self.latitude, self.longitude, self.name)
    }
}

/// The name with what it lies in. Nothing is said twice.
fn full(name: &str, around: [Option<&str>; 2]) -> String {
    let mut parts = vec![name];
    for part in around.into_iter().flatten() {
        if !part.is_empty() && !parts.contains(&part) {
            parts.push(part);
        }
    }
    parts.join(", ")
}

fn place(value: &Value) -> Option<Place> {
    let text = |key| value.get(key).and_then(Value::text);
    let degrees = |key, end: f64| {
        let number = value.get(key)?.number()?;
        (number.abs() <= end).then_some(number)
    };
    let name = text("name")?.trim().to_owned();
    let full = full(&name, [text("admin1"), text("country")]);
    (!name.is_empty()).then_some(())?;
    Some(Place {
        latitude: degrees("latitude", 90.0)?,
        longitude: degrees("longitude", 180.0)?,
        full,
        name,
    })
}

/// Read the answer of [`service`]. A place it describes badly is left out.
pub fn read(answer: &str) -> Result<Vec<Place>, String> {
    let answer = json::parse(answer).map_err(|_| "The answer could not be read.")?;
    let all = answer.get("results").map_or(&[][..], Value::items);
    Ok(all.iter().filter_map(place).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_has_its_name_in_the_language_of_the_person() {
        assert!(service(false).contains("language=en"));
        assert!(service(true).contains("language=fr"));
    }

    #[test]
    fn two_places_of_one_name_can_be_told_apart() {
        let all = read(
            r#"{"results":[{"name":"Paris","latitude":48.85,"longitude":2.35,"country":"France","admin1":"Ile-de-France"},
            {"name":"Paris","latitude":33.66,"longitude":-95.55,"country":"United States","admin1":"Texas"},
            {"name":"Singapore","latitude":1.29,"longitude":103.85,"country":"Singapore"}]}"#,
        )
        .unwrap();
        let names: Vec<_> = all.iter().map(|p| p.full.as_str()).collect();
        let wanted = [
            "Paris, Ile-de-France, France",
            "Paris, Texas, United States",
            "Singapore",
        ];
        assert_eq!(names, wanted);
        assert_eq!(all[1].request(), "33.66,-95.55,Paris");
    }

    #[test]
    fn nothing_found_is_an_empty_list_and_nonsense_is_an_error() {
        assert_eq!(read(r#"{"generationtime_ms":0.5}"#), Ok(vec![]));
        let bad = r#"{"results":[{"name":"A","latitude":91,"longitude":0},{"name":" ","latitude":1,"longitude":1},{"latitude":1}]}"#;
        assert_eq!(read(bad), Ok(vec![]));
        assert!(read("<html>").is_err());
    }
}
