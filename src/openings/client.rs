use reqwest::Client;
use std::collections::HashMap;

use crate::chess::Line;

use super::models::EcoOpening;
use super::parser::OpeningParser;

const ECO_A: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/refs/heads/master/ecoA.json";

const ECO_B: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/refs/heads/master/ecoB.json";

const ECO_C: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/refs/heads/master/ecoC.json";

const ECO_D: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/refs/heads/master/ecoD.json";

const ECO_E: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/refs/heads/master/ecoE.json";

pub struct OpeningClient {
    client: Client,
}

impl OpeningClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn load_category(
        &self,
        url: &str,
    ) -> Result<HashMap<String, EcoOpening>, reqwest::Error>
    {
        self.client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }


    
    pub async fn get_opening_lines(
        &self,
    ) -> Result<HashMap<String, Vec<Line>>, reqwest::Error> {
        let mut openings = HashMap::new();

        for url in [ECO_A, ECO_B, ECO_C, ECO_D, ECO_E] {
            let category = self.load_category(url).await?;

            for (_, opening) in category {
                let base_name = opening
                    .name
                    .split(':')
                    .next()
                    .unwrap_or(&opening.name)
                    .trim()
                    .to_string();

                openings
                    .entry(base_name)
                    .or_insert_with(Vec::new)
                    .push(
                        OpeningParser::parse_line(&opening.moves)
                    );
            }
        }

        Ok(openings)
    }
}