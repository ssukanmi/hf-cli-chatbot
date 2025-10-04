

use std::io::{stdin, stdout, Write};

use openai_api_rs::v1::{api::OpenAIClient, chat_completion::{ChatCompletionMessage, ChatCompletionRequest, Content, MessageRole}};

#[tokio::main]
async fn main() {
    let base_url = std::env::var("HF_BASE_URL").unwrap_or("https://router.huggingface.co/v1".to_string());
    let token = std::env::var("HF_TOKEN").expect("HF_TOKEN environment variable not set");

    let mut client = OpenAIClient::builder()
        .with_endpoint(base_url)
        .with_api_key(token)
        .build()
        .expect("Failed to create OpenAI client");

    let model = "Qwen/Qwen3-235B-A22B-Instruct-2507:cerebras";

    let mut messages = vec![];

    loop {
        print!("> ");
        stdout().flush().unwrap(); 
        let mut input = String::new();
        stdin().read_line(&mut input).expect("Failed to read input");
        let input = input.trim();
        messages.push(ChatCompletionMessage {
            role: MessageRole::user,
            content: Content::Text(input.to_string()),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        });

        let req = ChatCompletionRequest::new(model.to_string(), messages.clone());

        match client.chat_completion(req).await {
            Ok(response) => {
                if let Some(choice) = response.choices.first() {
                    if let Some(content) = choice.message.content.as_ref() {
                        println!("{}", content);
                        messages.push(ChatCompletionMessage {
                            role: MessageRole::assistant,
                            content: Content::Text(content.to_string()),
                            name: None,
                            tool_calls: None,
                            tool_call_id: None,
                        });
                    } else {
                        println!("No content in the response");
                    }
                } else {
                    println!("No choices in the response");
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        }
    }
}
