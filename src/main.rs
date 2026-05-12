use borsh::{BorshDeserialize, BorshSerialize};
use lapin::{Connection, ConnectionProperties, options::*, types::FieldTable, BasicProperties};
#[allow(deprecated)]
use tokio_amqp::LapinTokioExt;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct UserCreatedEventMessage {
    pub user_id: String,
    pub user_name: String,
}

#[tokio::main]
async fn main() {
    let conn = Connection::connect(
        "amqp://guest:guest@localhost:5672",
        #[allow(deprecated)]
        ConnectionProperties::default().with_tokio(),
    ).await.unwrap();

    let channel = conn.create_channel().await.unwrap();

    channel.queue_declare(
        "user_created",
        QueueDeclareOptions {
            durable: true,
            auto_delete: false,
            ..Default::default()
        },
        FieldTable::default(),
    ).await.unwrap();

    let messages = vec![
        UserCreatedEventMessage { user_id: "1".to_owned(), user_name: "2406495640-Amir".to_owned() },
        UserCreatedEventMessage { user_id: "2".to_owned(), user_name: "2406495640-Budi".to_owned() },
        UserCreatedEventMessage { user_id: "3".to_owned(), user_name: "2406495640-Cica".to_owned() },
        UserCreatedEventMessage { user_id: "4".to_owned(), user_name: "2406495640-Dira".to_owned() },
        UserCreatedEventMessage { user_id: "5".to_owned(), user_name: "2406495640-Emir".to_owned() },
    ];

    for msg in &messages {
        let payload = msg.try_to_vec().unwrap();
        channel.basic_publish(
            "",
            "user_created",
            BasicPublishOptions::default(),
            &payload,
            BasicProperties::default(),
        ).await.unwrap().await.unwrap();
        println!("Published: {:?}", msg);
    }
}
