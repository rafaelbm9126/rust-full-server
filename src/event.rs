use tokio::sync::broadcast::{Receiver, Sender, channel, error::RecvError};

#[derive(Debug, Clone)]
pub enum EventData {
    SendMessage(String),
}
impl EventData {
    pub fn new(message: String) -> Self {
        Self::SendMessage(message)
    }
}

#[derive(Debug, Clone)]
pub struct EventBody {
    pub data: EventData,
}
impl EventBody {
    pub fn new(data: EventData) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone)]
pub struct EventBus {
    pub tx: Sender<EventBody>,
}
impl EventBus {
    pub fn new() -> Self {
        let (tx, rx) = channel::<EventBody>(64);

        let mut rx = rx;
        tokio::spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(body) => {
                        println!("{:?}", body);
                    }
                    Err(RecvError::Lagged(n)) => {
                        eprintln!("lagged: {n}");
                    }
                    Err(RecvError::Closed) => {
                        eprintln!("channel closed");
                        break;
                    }
                }
            }
        });

        Self { tx }
    }

    pub fn subscribe(&self) -> Receiver<EventBody> {
        self.tx.subscribe()
    }
}
