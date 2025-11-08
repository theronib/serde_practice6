use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;
use std::io::Read;
use std::{fs::File, time::Duration};
use url::Url;
use uuid::Uuid;

use serde_yaml::to_string as to_yaml;
use toml::to_string as to_toml;

#[derive(Deserialize, Serialize, Debug)]
struct PublicTariff {
    id: u32,
    price: u32,
    #[serde(with = "humantime_serde")]
    duration: Duration,
    description: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct PrivateTariff {
    client_price: u32,
    #[serde(with = "humantime_serde")]
    duration: Duration,
    description: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct Stream {
    user_id: Uuid,
    is_private: bool,
    settings: u32,
    shard_url: Url,
    public_tariff: PublicTariff,
    private_tariff: PrivateTariff,
}

#[derive(Debug, Serialize, Deserialize)]
struct Gift {
    id: u32,
    price: u32,
    description: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Debug {
    #[serde(with = "humantime_serde")]
    duration: Duration,
    at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
enum RequestType {
    #[serde(rename = "success")]
    Success,
}

#[derive(Debug, Serialize, Deserialize)]
struct Request {
    #[serde(rename = "type")]
    request_type: RequestType,
    stream: Stream,
    gifts: Vec<Gift>,
    debug: Debug,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test() {
        let mut file = File::open("request.json").unwrap();
        let mut json_str = String::new();
        file.read_to_string(&mut json_str).unwrap();

        let request: Request = serde_json::from_str(&json_str).unwrap();
        assert_eq!(request.stream.public_tariff.id, 1);
        assert_eq!(request.stream.private_tariff.client_price, 250);
        assert_eq!(request.gifts.len(), 2);
        assert_eq!(request.gifts[0].description, "Gift 1");
    }
}

fn main() {
    // REQUEST
    println!("REQUEST STRUCT");
    let mut file = File::open("request.json").expect("Unable to open file");
    let mut json_str = String::new();
    file.read_to_string(&mut json_str)
        .expect("Unable to read file");

    let request: Request = serde_json::from_str(&json_str).expect("JSON was not well-formatted");
    println!("{:?}", request);

    let yaml_str = to_yaml(&request).unwrap();
    println!("YAML output: \n{}", yaml_str);
    let toml_str = to_toml(&request).unwrap();
    println!("TOML output: \n{}", toml_str);
}
