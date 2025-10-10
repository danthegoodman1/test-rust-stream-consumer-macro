use consumer_macros::consumer;
use consumer_registry::all;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    text: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Response {
    result: String,
}

// Pattern 1: Returns single output
#[consumer("input.text", produces = "output.uppercase")]
fn uppercase(event: Event) -> Option<Response> {
    Some(Response {
        result: event.text.to_uppercase(),
    })
}

// Pattern 2: Returns no output (side effects only)
#[consumer("input.text")]
fn log(event: Event) -> Option<()> {
    println!("[LOG] {}", event.text);
    None
}

// Pattern 3: Returns multiple outputs
#[consumer("input.text", produces = "output.words")]
fn split(event: Event) -> Option<Vec<Response>> {
    let words: Vec<Response> = event
        .text
        .split_whitespace()
        .map(|word| Response {
            result: word.to_string(),
        })
        .collect();

    if words.is_empty() {
        None
    } else {
        Some(words)
    }
}

fn main() {
    let event = json!({"text": "hello world"});

    println!("Event Stream Consumer Demo\n");

    for c in all() {
        println!("Consumer:");
        println!("  consumes: {}", c.consumes());
        println!("  produces: {}", c.produces().unwrap_or("<none>"));

        match c.execute(&event) {
            None => println!("  output:   None\n"),
            Some(outputs) => {
                println!("  output:   {} event(s)", outputs.len());
                for out in outputs {
                    println!("            {}", out);
                }
                println!();
            }
        }
    }
}
