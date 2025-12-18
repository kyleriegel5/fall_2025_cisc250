use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ServerConfig {
    pub address: String,
    pub public_dir: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_config_from_json() {
        let json = r#"
        {
            "address": "127.0.0.1:8080",
            "public_dir": "public"
        }
        "#;

        let config: ServerConfig = serde_json::from_str(json).unwrap();

        assert_eq!(config.address, "127.0.0.1:8080");
        assert_eq!(config.public_dir, "public");
    }
}