use console::Term;
use mosquitto_rs::{Client, QoS, Event};


const RAW: &'static str = "nh/flipdot/comfy/raw";

// 172.18.91.22
#[tokio::main]
async fn main() -> Result<(), mosquitto_rs::Error> {

    let client = Client::with_auto_id()?;
    let _ = client.connect("localhost", 
        1883,
        std::time::Duration::from_secs(5), 
        None
    ).await?;

    let subscriptions = client.subscriber().unwrap();

    client.subscribe(RAW, QoS::AtMostOnce).await?;

    let term = Term::stdout();
    let _ = term.clear_screen();

    loop {
        match subscriptions.recv().await {
            Ok(Event::Message(m)) if m.topic == RAW => handle_raw(m.payload),
            _ => ()
        }
    }
}

fn handle_raw(payload: Vec<u8>) {
    if payload.len() != 84 { return }
    let data: [u8; 84] = core::array::from_fn(|i| payload[i]);
    print_model(data);
}

fn print_model(data: [u8; 84]) {
    let term = Term::stdout();
    let _ = term.move_cursor_up(8);

    let res: [[char; 8]; 84] = core::array::from_fn( |i| format_byte(data[i]));
    let transposed: [[char; 84]; 8] = core::array::from_fn(|i| 
        core::array::from_fn(|y| res[y][i]));

    for outer in transposed.iter().rev() {
        let string: String = outer.iter().collect();
        println!("{}",string)
    }
}

fn format_byte(v: u8) -> [char; 8] {
    core::array::from_fn( |i| if v & (1 << i) > 0 { ' ' } else { '█' })
}
