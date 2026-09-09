use reqwest::Client;
use serde_json::Value;
use serde_json::json;
use std::io;
use std::io::Write;

pub async fn run_chat_loop(
    client: &Client,
    api_key: &str,
    url: &str,
) -> Result<(), reqwest::Error> {
    let mut conversation = String::from(
        "The following is a conversation with an AI assistant. The assistant is helpful, creative, clever, and very friendly.\n",
    );

    loop {
        print!("Human: ");
        io::stdout().flush().unwrap();

        let user_input = read_user_input();

        if user_input.to_lowercase() == "quit" || user_input.to_lowercase() == "exit" {
            break;
        }

        conversation.push_str("Human: ");
        conversation.push_str(&user_input);
        conversation.push_str("\nAI: ");

        // For OpenAI
        // let json = json!({
        //     "model": "text-davinci-003",
        //     "prompt": conversation,
        //     "temperature": 0.9,
        //     "max_tokens": 150,
        //     "top_p": 1.0,
        //     "frequency_penalty": 0.0,
        //     "presence_penalty": 0.6,
        //     "stop": [" Human:", " AI:"]
        // });
        // For Gemini
        let json = json!({
            "contents": [
                {
                    "parts": [
                        { "text": conversation }
                    ]
                }
            ]
        });

        let body = call_api(client, api_key, url, json).await?;
        let ai_response = get_ai_response(&body);

        println!("AI: {}", ai_response);

        conversation.push_str(ai_response);
        conversation.push('\n');
    }

    Ok(())
}

pub async fn call_api(
    client: &Client,
    api_key: &str,
    url: &str,
    json: serde_json::Value,
) -> Result<Value, reqwest::Error> {
    let response = client
        .post(url)
        // .header(header::AUTHORIZATION, format!("Bearer {}", api_key))
        .header("X-goog-api-key", api_key)
        // .header(header::CONTENT_TYPE, "application/json")
        .header("Content-Type", "application/json")
        .json(&json)
        .send()
        .await?;

    let body: Value = response.json().await?;
    Ok(body)
}

pub fn get_ai_response(body: &Value) -> &str {
    body["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("LLM returned None")
        .trim()
}

pub fn read_user_input() -> String {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).unwrap();
    user_input.trim().to_string()
}
