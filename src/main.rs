mod weather;
use std::fs;
use std::path::Path;
use chrono::{Duration, Utc};
use reqwest::header::USER_AGENT;
use crate::weather::alert::{AlertsResponse, PrintData, AlertProperties};

async fn get_weater_alerts() -> Result<AlertsResponse, Box<dyn::std::error::Error>> {
    let seven_days_ago = (Utc::now() - Duration::days(7)).to_rfc3339();
    let area = "CO";
    let params = [("area", area), ("limit", "500"), ("start", &seven_days_ago)];
    let starter_url = "https://api.weather.gov/alerts";
    let url = reqwest::Url::parse_with_params(starter_url, &params)?;

    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .header(USER_AGENT, "rusty-weather-client")
        .send()
        .await?;

    println!("Requested URL: {}", response.url());
    
    let alerts: AlertsResponse = response.json().await?;

    Ok(alerts)
}


async fn print_weather_alerts() -> Result<(), Box<dyn std::error::Error>> {
    let alerts = get_weater_alerts().await?;

    println!("Found {} alerts\n", alerts.features.len());

    for feature in alerts.features {
        let properties = feature.properties;
        properties.print_data();
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(e) = print_weather_alerts().await {
        eprintln!("Error: {}", e);
    }
}