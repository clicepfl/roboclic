use std::sync::Arc;

use config::config;
use sqlx::{SqlitePool, migrate::MigrateDatabase};
use teloxide::{
    dispatching::dialogue::{self, InMemStorage},
    prelude::*,
    utils::command::BotCommands,
};

use crate::{
    cmd_poll::PollState,
    commands::{Command, command_callback_query_handler, command_message_handler},
    directus::{Committee, update_committee},
};

mod cmd_authentication;
mod cmd_bureau;
mod cmd_poll;
// --------- //
mod commands;
mod config;
mod directus;
mod handle_link;
mod webhook;

pub type HandlerResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

async fn init_db() -> SqlitePool {
    let database_url = config()
        .database_url
        .clone()
        .unwrap_or_else(|| format!("sqlite://{}/db.sqlite", config::config().data_dir));

    if !sqlx::Sqlite::database_exists(&database_url).await.unwrap() {
        sqlx::Sqlite::create_database(&database_url).await.unwrap();
    }

    let database = SqlitePool::connect(&database_url).await.unwrap();
    sqlx::migrate!().run(&database).await.unwrap();

    database
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    update_committee(vec![Committee {
        id: 1,
        name: "".into(),
        poll_count: Some(15),
    }])
    .await;

    log::info!("Loading config files");
    config::config();
    let database = init_db().await;

    let bot = Bot::new(config::config().bot_token.clone());
    let alert_bot = bot.clone();
    bot.set_my_commands(Command::bot_commands()).await.unwrap();

    log::info!("Initializing dispatchers");
    let message_handler = Update::filter_message().chain(command_message_handler());
    let callback_handler = Update::filter_callback_query().chain(command_callback_query_handler());

    let mut bot_dispatcher = Dispatcher::builder(
        bot,
        dialogue::enter::<Update, InMemStorage<PollState>, PollState, _>()
            .branch(message_handler)
            .branch(callback_handler),
    )
    .default_handler(|_| async move {})
    .error_handler(LoggingErrorHandler::with_custom_text(
        "An error has occurred in the dispatcher",
    ))
    .dependencies(dptree::deps![
        InMemStorage::<PollState>::new(),
        Arc::new(database)
    ])
    .enable_ctrlc_handler()
    .build();

    tokio::spawn(async move {
        rocket::build()
            .manage(alert_bot)
            .mount("/", rocket::routes![webhook::post_message])
            .launch()
            .await
            .expect("Rocket should launch without issue");
    });

    log::info!("Starting command bot");
    bot_dispatcher.dispatch().await;
}
