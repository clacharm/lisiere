//! Asks an outside player for its orders: a model served by Ollama, or any program that answers
//! over HTTP on this computer or on the local network.

use std::fmt::Write as _;
use std::time::Duration;

use lisiere_rules::battle::{Battle, Order};
use lisiere_rules::data::{GameData, Scenario};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::report::{MOST_OPTIONS, Report, report};

/// Where Ollama answers unless told otherwise.
pub const OLLAMA: &str = "http://localhost:11434";

/// How long a player can think about an answer.
const PATIENCE: Duration = Duration::from_secs(120);
/// How long to wait for the list of the models.
const GLANCE: Duration = Duration::from_secs(2);
/// The longest answer read, in bytes.
const LONGEST: u64 = 1_000_000;
/// The most orders taken from one answer.
const AT_ONCE: usize = 10;

/// Someone who plays from outside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Player {
    /// A model served by Ollama.
    Ollama {
        /// Address of the server.
        address: String,
        /// Name of the model, such as `qwen3:4b`.
        model: String,
    },
    /// A program that receives the report and answers with numbers.
    Program {
        /// Where the report is sent.
        address: String,
    },
}

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Silence {
    /// Nobody there, or too slow.
    #[error("l'IA extérieure ne répond pas : {0}")]
    Unreachable(String),
    /// Ollama does not have this model.
    #[error("modèle « {0} » absent d'Ollama, l'installer avec « ollama pull {0} »")]
    Absent(String),
    /// The answer makes no sense.
    #[error("réponse incomprise : {0}")]
    Unclear(String),
}

/// What a player answers.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
struct Answer {
    /// The numbers of the options chosen, in the order to carry them out.
    #[serde(default)]
    choices: Vec<usize>,
    /// The same with a single one.
    #[serde(default)]
    choice: Option<usize>,
}

impl Player {
    /// The model of an Ollama server, or a program when there is no model.
    #[must_use]
    pub fn at(address: Option<String>, model: Option<String>) -> Self {
        match (address, model) {
            (Some(address), None) => Self::Program { address },
            (address, model) => Self::Ollama {
                address: address.unwrap_or_else(|| OLLAMA.into()),
                model: model.unwrap_or_default(),
            },
        }
    }

    /// The name shown to the player.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Ollama { model, .. } => model,
            Self::Program { address } => address,
        }
    }

    /// The next orders of the side that acts, the first ones to carry out first. The rules must
    /// still check them one after the other: the first may make the others impossible.
    ///
    /// # Errors
    /// Nobody answers, or not in the way expected.
    pub fn orders(
        &self,
        data: &GameData,
        scenario: &Scenario,
        battle: &Battle,
    ) -> Result<Vec<Order>, Silence> {
        let options = battle.options(data, MOST_OPTIONS);
        // Nothing to choose: no need to wait for an answer.
        if options.len() == 1 {
            return Ok(options);
        }
        let report = report(data, scenario, battle, &options);
        let answer = match self {
            Self::Program { address } => {
                let report =
                    serde_json::to_value(&report).map_err(|error| Silence::Unclear(error.to_string()))?;
                post(address, &report, |error| error)?.to_string()
            }
            Self::Ollama { address, model } => {
                let address = format!("{}/api/chat", address.trim_end_matches('/'));
                let answer = post(&address, &question(model, &report), |_| {
                    Silence::Absent(model.clone())
                })?;
                let text = answer["message"]["content"].as_str();
                text.ok_or_else(|| Silence::Unclear(short(&answer.to_string())))?
                    .to_owned()
            }
        };
        chosen(&answer, &options)
    }
}

/// The models that an Ollama server has, or none without a server.
#[must_use]
pub fn models(address: &str) -> Vec<String> {
    let address = format!("{}/api/tags", address.trim_end_matches('/'));
    let answer = agent(GLANCE).get(&address).call().ok();
    let answer: Option<Value> =
        answer.and_then(|mut answer| answer.body_mut().with_config().limit(LONGEST).read_json().ok());
    let models = answer.as_ref().and_then(|answer| answer["models"].as_array());
    let names = models
        .into_iter()
        .flatten()
        .filter_map(|model| model["name"].as_str());
    names.map(ToOwned::to_owned).collect()
}

fn agent(patience: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(patience))
        // The report goes where the player has said, and nowhere else.
        .max_redirects(0)
        .proxy(None)
        .build()
        .new_agent()
}

/// Sends a question. `absent` says what a server means when it finds nothing.
fn post(address: &str, body: &Value, absent: impl Fn(Silence) -> Silence) -> Result<Value, Silence> {
    let mut answer = agent(PATIENCE)
        .post(address)
        .send_json(body)
        .map_err(|error| match error {
            ureq::Error::StatusCode(404) => absent(Silence::Unreachable(error.to_string())),
            error => Silence::Unreachable(error.to_string()),
        })?;
    let body = answer.body_mut().with_config().limit(LONGEST);
    body.read_json()
        .map_err(|error| Silence::Unclear(error.to_string()))
}

/// The orders that an answer chooses.
fn chosen(answer: &str, options: &[Order]) -> Result<Vec<Order>, Silence> {
    let unclear = || Silence::Unclear(short(answer));
    // Some models talk around what they are asked for.
    let text = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(start, end)| answer.get(start..=end));
    let answer: Answer = serde_json::from_str(text.ok_or_else(unclear)?).map_err(|_| unclear())?;
    let mut orders = Vec::new();
    for number in answer.choices.into_iter().chain(answer.choice).take(AT_ONCE) {
        let order = options.get(number).ok_or_else(unclear)?;
        if !orders.contains(order) {
            orders.push(order.clone());
        }
    }
    if orders.is_empty() {
        Err(unclear())
    } else {
        Ok(orders)
    }
}

fn short(text: &str) -> String {
    text.chars().take(120).collect()
}

const RULES: &str = "You command one side of a turn-based tactical battle on hexagons. \
The attackers win if they hold every objective at the end of the last turn; otherwise the defenders win. \
Good habits: fire with machine guns, mortars and guns before moving; approach through cover (woods, houses); \
attackers must keep moving towards the objectives, or time runs out; defenders stay in cover on the objectives; \
never leave men in the open in front of enemies; use anti-tank weapons against vehicles. \
A unit that has fired in the fire phase cannot move afterwards. \
Choose from the numbered options only. Answer with JSON: {\"choices\": [numbers]}, the first to carry out first, \
at most 5 of them, each for different units. Choose the last option alone to end the phase when nothing else is worth it.";

/// What is asked to a language model.
fn question(model: &str, report: &Report) -> Value {
    json!({
        "model": model,
        "stream": false,
        "think": false,
        "format": {
            "type": "object",
            "properties": {"choices": {
                "type": "array", "items": {"type": "integer"}, "minItems": 1, "maxItems": 5
            }},
            "required": ["choices"]
        },
        "options": {"temperature": 0.3, "num_ctx": 8192},
        "messages": [
            {"role": "system", "content": RULES},
            {"role": "user", "content": tell(report)}
        ]
    })
}

/// The report in short lines: small models read them better than a map.
fn tell(report: &Report) -> String {
    let mut text = String::new();
    let duty = if report.attacks { "attack" } else { "defend" };
    let night = if report.night { ", at night" } else { "" };
    // Writing in a string never fails.
    let _ = writeln!(
        text,
        "Turn {} of {}{night}. Phase: {}. You are {} and you {duty}.",
        report.turn, report.turns, report.phase, report.side
    );
    for objective in &report.objectives {
        let holder = if objective.ours { "yours" } else { "to take" };
        let _ = writeln!(
            text,
            "Objective {} in {}: {holder}.",
            objective.name, objective.at
        );
    }
    for (title, units) in [("Your units", &report.friends), ("Enemies seen", &report.enemies)] {
        let _ = writeln!(text, "{title}:");
        for unit in units {
            let _ = writeln!(
                text,
                "- {} #{} in {}: {} left, fire {}, range {}, {}",
                unit.name, unit.id, unit.at, unit.left, unit.fire, unit.range, unit.state
            );
        }
    }
    let _ = writeln!(text, "Options:");
    for option in &report.options {
        let _ = writeln!(text, "{}. {}", option.number, option.text);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;
    use std::path::Path;

    fn options() -> Vec<Order> {
        vec![
            Order::Rally { unit: 4 },
            Order::Rally { unit: 7 },
            Order::EndPhase,
        ]
    }

    #[test]
    fn an_answer_chooses_by_number() {
        let options = options();
        assert_eq!(
            chosen("{\"choices\": [1, 0, 1]}", &options),
            Ok(vec![options[1].clone(), options[0].clone()])
        );
        assert_eq!(chosen("{\"choice\": 2}", &options), Ok(vec![Order::EndPhase]));
        let talkative = "Of course! {\"choices\": [0]} is my choice.";
        assert_eq!(chosen(talkative, &options), Ok(vec![options[0].clone()]));
    }

    #[test]
    fn a_strange_answer_gives_no_order() {
        for answer in [
            "",
            "attack!",
            "{\"choices\": [9]}",
            "{\"choices\": []}",
            "{\"choices\": [-1]}",
            "}{",
        ] {
            assert!(
                matches!(chosen(answer, &options()), Err(Silence::Unclear(_))),
                "{answer}"
            );
        }
    }

    /// Answers once with this text, and gives back what was asked.
    fn serve(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        serve_with("200 OK", answer)
    }

    fn serve_with(status: &'static str, answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let address = format!("http://{}", listener.local_addr().expect("an address"));
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a visitor");
            let (mut asked, mut part) = (Vec::new(), [0; 4096]);
            loop {
                let read = stream.read(&mut part).expect("a question");
                asked.extend_from_slice(&part[..read]);
                let text = String::from_utf8_lossy(&asked).to_lowercase();
                let length = text
                    .split("content-length: ")
                    .nth(1)
                    .and_then(|rest| rest.lines().next());
                let length = length.and_then(|length| length.trim().parse::<usize>().ok());
                let body = text.find("\r\n\r\n").map(|end| asked.len() - end - 4);
                if read == 0 || length.zip(body).is_some_and(|(length, body)| body >= length) {
                    break;
                }
            }
            let head = "content-type: application/json\r\nconnection: close\r\ncontent-length:";
            write!(
                stream,
                "HTTP/1.1 {status}\r\n{head} {}\r\n\r\n{answer}",
                answer.len()
            )
            .expect("an answer");
            String::from_utf8_lossy(&asked).into_owned()
        });
        (address, server)
    }

    #[test]
    fn a_program_and_a_model_both_play() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data");
        let scenario = &data.scenarios["farm"];
        let mut battle = Battle::new(&data, scenario, 1);
        while battle.options(&data, MOST_OPTIONS).len() == 1 {
            battle.apply(&data, Order::EndPhase).expect("allowed");
        }
        let first = battle.options(&data, MOST_OPTIONS)[0].clone();

        let (address, server) = serve("{\"choice\": 0}");
        let program = Player::at(Some(address), None);
        assert_eq!(program.orders(&data, scenario, &battle), Ok(vec![first.clone()]));
        assert!(server.join().expect("a question").contains("\"options\""));

        let (address, server) = serve("{\"message\": {\"content\": \"{\\\"choices\\\": [0]}\"}}");
        let model = Player::at(Some(address), Some("small".into()));
        assert_eq!(model.orders(&data, scenario, &battle), Ok(vec![first]));
        assert!(server.join().expect("a question").starts_with("POST /api/chat"));
    }

    #[test]
    fn a_model_that_is_not_installed_is_named() {
        let (address, server) = serve_with("404 Not Found", "{}");
        let silence = post(&address, &json!({}), |_| Silence::Absent("small".into()));
        assert_eq!(silence, Err(Silence::Absent("small".into())));
        server.join().expect("a question");
    }

    #[test]
    fn nobody_there_is_said() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data");
        let scenario = &data.scenarios["farm"];
        let mut battle = Battle::new(&data, scenario, 1);
        while battle.options(&data, MOST_OPTIONS).len() == 1 {
            battle.apply(&data, Order::EndPhase).expect("allowed");
        }
        let closed = TcpListener::bind("127.0.0.1:0").expect("a port");
        let address = format!("http://{}", closed.local_addr().expect("an address"));
        drop(closed);
        let player = Player::at(Some(address.clone()), None);
        assert!(matches!(
            player.orders(&data, scenario, &battle),
            Err(Silence::Unreachable(_))
        ));
        assert!(models(&address).is_empty());
    }
}
