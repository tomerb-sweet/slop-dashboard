//! The weather outside, from Open-Meteo. Without a place it is always raining.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use serde::Deserialize;

use crate::forge::{Problem, run};

const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
const CITIES: &str = "https://geocoding-api.open-meteo.com/v1/search";
const INTERVAL: Duration = Duration::from_secs(20 * 60);
const RETRY: Duration = Duration::from_secs(3 * 60);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Weather {
    Clear,
    Fair,
    Cloudy,
    Fog,
    Drizzle,
    #[default]
    Rain,
    Downpour,
    Snow,
    Storm,
}

impl Weather {
    pub const ALL: [Weather; 9] = [
        Weather::Rain,
        Weather::Clear,
        Weather::Fair,
        Weather::Cloudy,
        Weather::Fog,
        Weather::Drizzle,
        Weather::Downpour,
        Weather::Snow,
        Weather::Storm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "clear",
            Weather::Fair => "fair",
            Weather::Cloudy => "cloudy",
            Weather::Fog => "fog",
            Weather::Drizzle => "drizzle",
            Weather::Rain => "rain",
            Weather::Downpour => "downpour",
            Weather::Snow => "snow",
            Weather::Storm => "storm",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.name() == name)
    }

    /// From a WMO weather code, as Open-Meteo groups them.
    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 | 1 => Weather::Clear,
            2 => Weather::Fair,
            3 => Weather::Cloudy,
            45 | 48 => Weather::Fog,
            51..=57 => Weather::Drizzle,
            61 | 63 | 66 | 80 | 81 => Weather::Rain,
            65 | 67 | 82 => Weather::Downpour,
            71..=77 | 85 | 86 => Weather::Snow,
            95..=99 => Weather::Storm,
            _ => return None,
        })
    }
}

/// Coordinates, rounded to about 10 km: enough for the weather, and nobody learns the address.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    latitude: f64,
    longitude: f64,
}

impl Point {
    pub fn new(latitude: f64, longitude: f64) -> Self {
        let round = |degrees: f64| (degrees * 10.0).round() / 10.0;
        Point {
            latitude: round(latitude),
            longitude: round(longitude),
        }
    }

    /// Reads what `to_string` wrote.
    pub fn parse(text: &str) -> Option<Self> {
        let (latitude, longitude) = text.trim().split_once(' ')?;
        Some(Point::new(latitude.parse().ok()?, longitude.parse().ok()?))
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {}", self.latitude, self.longitude)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    City(String),
    Point(Point),
}

#[derive(Debug, PartialEq)]
pub enum Report {
    Weather(Weather),
    UnknownCity(String),
}

/// Reports the weather at the last place received, until the channel closes.
pub fn watch(places: Receiver<Option<Place>>, report: impl Fn(Report)) {
    follow(places, get, report);
}

fn follow(
    places: Receiver<Option<Place>>,
    get: impl Fn(&str, &[String]) -> Result<Vec<u8>, Problem>,
    report: impl Fn(Report),
) {
    let mut place = None;
    loop {
        let wait = match &place {
            None => None,
            Some(Place::City(city)) => match find_city(&get, city) {
                Ok(Some(point)) => {
                    place = Some(Place::Point(point));
                    continue;
                }
                Ok(None) => {
                    report(Report::UnknownCity(city.clone()));
                    None
                }
                Err(e) => {
                    eprintln!("couldn't look up the city: {e:?}");
                    Some(RETRY)
                }
            },
            Some(Place::Point(point)) => match current(&get, *point) {
                Ok(weather) => {
                    report(Report::Weather(weather));
                    Some(INTERVAL)
                }
                Err(e) => {
                    eprintln!("couldn't get the weather: {e:?}");
                    Some(RETRY)
                }
            },
        };
        let next = match wait {
            Some(wait) => places.recv_timeout(wait),
            None => places.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match next {
            Ok(next) => {
                if next.is_none() {
                    report(Report::Weather(Weather::default()));
                }
                place = next;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn get(url: &str, query: &[String]) -> Result<Vec<u8>, Problem> {
    let mut args = vec!["--silent", "--show-error", "--fail", "--get", url];
    for pair in query {
        args.extend(["--data-urlencode", pair]);
    }
    run("curl", &args)
}

type Get<'a> = &'a dyn Fn(&str, &[String]) -> Result<Vec<u8>, Problem>;

fn find_city(get: Get, city: &str) -> Result<Option<Point>, Problem> {
    #[derive(Deserialize)]
    struct Found {
        #[serde(default)]
        results: Vec<City>,
    }
    #[derive(Deserialize)]
    struct City {
        latitude: f64,
        longitude: f64,
    }
    let body = get(CITIES, &[format!("name={city}"), "count=1".into()])?;
    let found: Found = read(&body)?;
    Ok(found
        .results
        .first()
        .map(|c| Point::new(c.latitude, c.longitude)))
}

fn current(get: Get, point: Point) -> Result<Weather, Problem> {
    #[derive(Deserialize)]
    struct Forecast {
        current: Current,
    }
    #[derive(Deserialize)]
    struct Current {
        weather_code: u8,
    }
    let query = [
        format!("latitude={}", point.latitude),
        format!("longitude={}", point.longitude),
        "current=weather_code".into(),
    ];
    let forecast: Forecast = read(&get(FORECAST, &query)?)?;
    let code = forecast.current.weather_code;
    Weather::from_code(code).ok_or_else(|| format!("unknown weather code {code}").into())
}

fn read<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, Problem> {
    serde_json::from_slice(body).map_err(|e| format!("unexpected response: {e}").into())
}

/// The time of day in the city.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Daytime {
    Dawn,
    Day,
    Dusk,
    #[default]
    Night,
}

impl Daytime {
    pub fn at(hour: i8) -> Self {
        match hour {
            5..7 => Daytime::Dawn,
            7..17 => Daytime::Day,
            17..19 => Daytime::Dusk,
            _ => Daytime::Night,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Daytime::Dawn => "dawn",
            Daytime::Day => "day",
            Daytime::Dusk => "dusk",
            Daytime::Night => "night",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::mpsc::channel;

    /// Runs `follow` over `places` and returns its requests and reports.
    fn followed(places: Vec<Option<Place>>) -> (Vec<String>, Vec<Report>) {
        let (tx, rx) = channel();
        for place in places {
            tx.send(place).unwrap();
        }
        drop(tx);
        let (requests, reports) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let get = |url: &str, query: &[String]| {
            requests.borrow_mut().push(query.join("&"));
            Ok(match (url, query[0].as_str()) {
                (CITIES, "name=Springfield") => {
                    br#"{"results":[{"name":"Springfield","latitude":12.345,"longitude":-6.789}],"generationtime_ms":1.0}"#.to_vec()
                }
                (CITIES, _) => br#"{"generationtime_ms":0.5}"#.to_vec(),
                _ => br#"{"latitude":12.3,"current":{"time":"2026-12-28T16:00","interval":900,"weather_code":73}}"#.to_vec(),
            })
        };
        follow(rx, get, |r| reports.borrow_mut().push(r));
        (requests.into_inner(), reports.into_inner())
    }

    #[test]
    fn a_city_is_looked_up_first() {
        let (requests, reports) = followed(vec![Some(Place::City("Springfield".into()))]);
        assert_eq!(
            requests,
            [
                "name=Springfield&count=1",
                "latitude=12.3&longitude=-6.8&current=weather_code"
            ]
        );
        assert_eq!(reports, [Report::Weather(Weather::Snow)]);
    }

    #[test]
    fn an_unknown_city_is_reported() {
        let (_, reports) = followed(vec![Some(Place::City("Nowhere".into()))]);
        assert_eq!(reports, [Report::UnknownCity("Nowhere".into())]);
    }

    #[test]
    fn without_a_place_nothing_is_asked() {
        assert_eq!(followed(vec![]), (vec![], vec![]));
        let (requests, reports) = followed(vec![None]);
        assert!(requests.is_empty());
        assert_eq!(reports, [Report::Weather(Weather::Rain)]);
    }

    #[test]
    fn points_are_rounded_and_survive_saving() {
        let point = Point::new(-12.3456, 65.4321);
        assert_eq!(point.to_string(), "-12.3 65.4");
        assert_eq!(Point::parse(&point.to_string()), Some(point));
        assert_eq!(Point::parse(""), None);
    }

    #[test]
    fn names_are_unique() {
        for weather in Weather::ALL {
            assert_eq!(Weather::from_name(weather.name()), Some(weather));
        }
    }

    #[test]
    fn the_sky_follows_the_clock() {
        let names = [0, 5, 7, 16, 17, 19, 23].map(|hour| Daytime::at(hour).name());
        assert_eq!(
            names,
            ["night", "dawn", "day", "day", "dusk", "night", "night"]
        );
    }
}
