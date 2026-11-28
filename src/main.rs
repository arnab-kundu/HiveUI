slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;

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
