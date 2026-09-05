use reqwest::Client;

use crate::chess::Line;

use super::models::EcoOpening;
use super::parser::OpeningParser;

const ECO_A: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/master/ecoA.json";

const ECO_B: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/master/ecoB.json";

const ECO_C: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/master/ecoC.json";

const ECO_D: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/master/ecoD.json";

const ECO_E: &str =
    "https://raw.githubusercontent.com/JeffML/eco.json/master/ecoE.json";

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
    ) -> Result<Vec<EcoOpening>, reqwest::Error> {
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
        opening_name: &str,
    ) -> Result<Vec<Line>, reqwest::Error> {
        let mut result = Vec::new();

        for url in [ECO_A, ECO_B, ECO_C, ECO_D, ECO_E] {
            let openings = self.load_category(url).await?;

            for opening in openings {
                if opening.name.contains(opening_name) {
                    result.push(
                        OpeningParser::parse_line(&opening.moves)
                    );
                }
            }
        }

        Ok(result)
    }
}