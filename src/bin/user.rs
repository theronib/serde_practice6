use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct User {
    name: String,
    email: String,
    birth_date: String,
}

fn main() {
    // USER
    println!("USER STRUCT");
    let user_1 = User {
        name: "Alice".to_string(),
        email: "example@gmail.com".to_string(),
        birth_date: "1990-01-01".to_string(),
    };

    let json = serde_json::to_string(&user_1).expect("Serialization failed");
    println!("Serialized JSON: {}", json);

    let deserialized_user_1: User = serde_json::from_str(&json).expect("Deserialize error");
    println!("Deserialized User: {:?}", deserialized_user_1);
}
