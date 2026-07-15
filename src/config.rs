use serde::Deserialize;

#[derive(Deserialize, Default, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub struct Config {
    pub capsule_address: Option<String>,
}
