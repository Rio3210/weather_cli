// Weather CLI — type a city name, get its current weather plus AI outfit advice.
// Weather data from Open-Meteo (free, no key); outfit advice from Groq (needs a key).

use serde::{Deserialize, Serialize};
use std::env;

#[derive(Deserialize)]
struct GeoResponse {
    results: Option<Vec<GeoResult>>,
}

#[derive(Deserialize)]
struct GeoResult {
    name: String,
    latitude: f64,
    longitude: f64,
    country: String,
}

#[derive(Deserialize)]
struct ForecastResponse {
    current: CurrentWeather,
    current_units: CurrentUnits,
}

#[derive(Deserialize)]
struct CurrentWeather {
    temperature_2m: f64,
    wind_speed_10m: f64,
    weather_code: u8,
}

#[derive(Deserialize)]
struct CurrentUnits {
    temperature_2m: String,
    wind_speed_10m: String,
}

// Groq's chat API. Message is sent and received, so it derives both.
#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: weather_cli <city name>");
        eprintln!("Example: weather_cli London");
        std::process::exit(1);
    }
    let city = args.join(" ");

    // Turn the city name into coordinates.
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        city
    );
    let geo: GeoResponse = reqwest::blocking::get(&geo_url)?.json()?;

    let place = match geo.results {
        Some(list) if !list.is_empty() => list.into_iter().next().unwrap(),
        _ => {
            eprintln!("Could not find a city named \"{}\". Check the spelling?", city);
            std::process::exit(1);
        }
    };

    // Fetch current weather at those coordinates.
    let forecast_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,wind_speed_10m,weather_code",
        place.latitude, place.longitude
    );
    let forecast: ForecastResponse = reqwest::blocking::get(&forecast_url)?.json()?;

    let cw = &forecast.current;
    let units = &forecast.current_units;

    println!();
    println!("📍 {}, {}", place.name, place.country);
    println!("   {}", describe_weather(cw.weather_code));
    println!("🌡  Temperature: {}{}", cw.temperature_2m, units.temperature_2m);
    println!("💨 Wind:        {}{}", cw.wind_speed_10m, units.wind_speed_10m);
    println!();

    // Outfit advice is optional — only runs if a real key is configured.
    match env::var("GROQ_API_KEY") {
        Ok(key) if key != "your_key_here" && !key.trim().is_empty() => {
            let summary = format!(
                "In {}, {}: {}, temperature {}{}, wind {}{}.",
                place.name,
                place.country,
                describe_weather(cw.weather_code).trim(),
                cw.temperature_2m,
                units.temperature_2m,
                cw.wind_speed_10m,
                units.wind_speed_10m,
            );

            match suggest_outfit(&key, &summary) {
                Ok(advice) => {
                    println!("👕 What to wear:");
                    println!("   {}", advice.trim());
                    println!();
                }
                Err(e) => eprintln!("(Couldn't get an outfit suggestion: {})", e),
            }
        }
        _ => {
            println!("💡 Tip: add a free Groq API key to .env to get outfit advice.");
            println!();
        }
    }

    Ok(())
}

fn suggest_outfit(api_key: &str, weather_summary: &str) -> Result<String, Box<dyn std::error::Error>> {
    let body = ChatRequest {
        // Swap for a current model if this one is retired: https://console.groq.com/docs/models
        model: "llama-3.1-8b-instant".to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: "You are a concise assistant. Given current weather, suggest what a \
                          person should wear in ONE short, friendly sentence. No preamble."
                    .to_string(),
            },
            Message {
                role: "user".to_string(),
                content: weather_summary.to_string(),
            },
        ],
    };

    let client = reqwest::blocking::Client::new();
    let response: ChatResponse = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()?
        .error_for_status()?
        .json()?;

    let advice = response
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .unwrap_or_else(|| "No suggestion available.".to_string());

    Ok(advice)
}

// Open-Meteo reports sky condition as a numeric WMO code.
fn describe_weather(code: u8) -> &'static str {
    match code {
        0 => "☀️  Clear sky",
        1..=3 => "⛅ Partly cloudy",
        45 | 48 => "🌫  Foggy",
        51..=57 => "🌦  Drizzle",
        61..=67 => "🌧  Rain",
        71..=77 => "❄️  Snow",
        80..=82 => "🌧  Rain showers",
        85 | 86 => "🌨  Snow showers",
        95..=99 => "⛈  Thunderstorm",
        _ => "🌡  Unknown conditions",
    }
}
