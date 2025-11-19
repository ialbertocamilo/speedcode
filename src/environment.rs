

use once_cell::sync::Lazy;
pub struct Environment {

    pub development: bool,
}
impl Environment {
    pub fn new() -> Self {
        Self {
            development: std::env::var("DEVELOPMENT").unwrap_or(false.to_string()) == "1",
        }
    }
}

pub static ENVIRONMENT: Lazy<Environment> = Lazy::new(|| Environment::new());
