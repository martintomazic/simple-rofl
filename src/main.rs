use std::env;
use std::fs;

fn main() {
    println!("Hello, world!");

    let secret = fs::read_to_string("/run/secrets/mysecret")
        .unwrap_or_else(|e| format!("error reading secret: {e}"));
    println!("mysecret: {secret}");

    let public_var = env::var("PUBLIC_VAR").unwrap_or_else(|_| "not set".to_string());
    println!("PUBLIC_VAR: {public_var}");

    let secret_var = env::var("SECRET_VAR").unwrap_or_else(|_| "not set".to_string());
    println!("SECRET_VAR: {secret_var}");
}
