use teloxide::{
    Bot,
    requests::{Requester, ResponseResult},
    types::{ChatId, Message},
};

use crate::config;

pub async fn alert(bot: Bot, message: &String) -> ResponseResult<Message> {
    let chat_id = config::config().alert_chat_id;
    let chat_id = ChatId(chat_id);

    bot.send_message(chat_id, message).await
}
