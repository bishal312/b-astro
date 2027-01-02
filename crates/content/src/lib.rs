//! Loads the lesson text and facts. Files are embedded so the web build works.

use b_astro_core::{locate, Graha, Longitude, Rashi};
use serde::{de::DeserializeOwned, Deserialize};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrahaInfo {
    pub id: String,
    pub english: String,
    pub karaka: String,
    /// Rahu and ketu have no weekday, and schools disagree on their exaltation.
    pub day: Option<String>,
    pub exalted: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RashiInfo {
    pub id: String,
    pub english: String,
    pub element: String,
    pub modality: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NakshatraInfo {
    pub name: String,
    pub deity: String,
    pub symbol: String,
}

#[derive(Debug)]
pub struct Lesson {
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Debug)]
pub struct Library {
    pub grahas: Vec<GrahaInfo>,
    pub rashis: Vec<RashiInfo>,
    pub nakshatras: Vec<NakshatraInfo>,
    pub lessons: Vec<Lesson>,
}

#[derive(Deserialize)]
struct File<T> {
    items: Vec<T>,
}

fn parse<T: DeserializeOwned>(file: &str, text: &str) -> Result<Vec<T>, String> {
    toml::from_str::<File<T>>(text)
        .map(|f| f.items)
        .map_err(|e| format!("{file}: {e}"))
}

/// The first line of a lesson is its `# Title`.
fn lesson(text: &'static str) -> Result<Lesson, String> {
    let (first, body) = text.split_once('\n').ok_or("lesson is empty")?;
    let title = first.strip_prefix("# ").ok_or("lesson need a # title")?;
    Ok(Lesson { title: title.trim(), body: body.trim() })
}

/// Fails if the file entries don't match what the core expects, in order.
fn check(file: &str, found: Vec<&str>, expected: Vec<String>) -> Result<(), String> {
    if found == expected {
        Ok(())
    } else {
        Err(format!("{file}: expected {expected:?}, found {found:?}"))
    }
}

pub fn load() -> Result<Library, String> {
    
}