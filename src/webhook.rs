use rocket::State;
use teloxide::{
    Bot,
    requests::{Requester, ResponseResult},
    types::{ChatId, Message},
};

use crate::config;

#[rocket::post("/alert?<secret>&<message>")]
pub async fn post_message(
    secret: String,
    message: String,
    state: &State<Bot>,
) -> Result<(), &'static str> {
    if secret != config::config().webhook_secret {
        Err("Wrong webhook secret provided")
    } else {
        let bot: &Bot = state;
        alert(bot, &message)
            .await
            .map_or(Err("Could not send message"), |_| Ok(()))
    }
}

pub async fn alert(bot: &Bot, message: &String) -> ResponseResult<Message> {
    let chat_id = config::config().alert_chat_id;
    let chat_id = ChatId(chat_id);

    bot.send_message(chat_id, message).await
}
