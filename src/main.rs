slint::include_modules!();

use chrono::Timelike;

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;

    let hour = chrono::Local::now().hour();
    let greeting = match hour {
        5..=11 => "Good morning",
        12..=17 => "Good Afternoon",
        18..=21 => "Good evening",
        22..=23 | 0..=4 => "Hello night owl",
        _ => "Hello there",
    };
    app.set_greetings_string(greeting.into());

    app.on_send_message(|message| {
        let message = message.trim();
        if !message.is_empty() {
            println!("[HiveUI] Message submitted: {message}");
        }
    });

    app.on_new_chat(|| {
        println!("[HiveUI] New chat requested");
    });

    app.on_navigation(|destination| {
        println!("[HiveUI] Navigation requested: {destination}");
    });

    app.on_conversation_selected(|conversation| {
        println!("[HiveUI] Conversation selected: {conversation}");
    });

    app.run()
}
