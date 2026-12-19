use actually_beep::beep_with_hz_and_millis;
use std::thread;
use std::time::Duration;
use std::io;
use rand::RngExt;
use std::sync::mpsc::channel;

pub fn sound(s: u8) {
    match s {
        1 => beep_with_hz_and_millis(400, 1000).unwrap(),
        2 => beep_with_hz_and_millis(450, 1000).unwrap(),
        3 => beep_with_hz_and_millis(500, 1000).unwrap(),
        4 => beep_with_hz_and_millis(525, 1000).unwrap(),
        5 => {
          beep_with_hz_and_millis(330, 1000).unwrap();
          beep_with_hz_and_millis(262, 1000).unwrap();
          beep_with_hz_and_millis(294, 1000).unwrap();
          beep_with_hz_and_millis(262, 1000).unwrap();
          beep_with_hz_and_millis(4186, 500).unwrap();  
        }, // Lose
        _ => {
            println!("Invalid sound number: {}", s);
        }
    }
    thread::sleep(Duration::from_millis(1000));
}

fn main() -> io::Result<()> {
    for i in 1..=4 {
        clearscreen::clear().expect("failed to clear screen");
        println!("playing test sound: {}", i);
        sound(i);
        thread::sleep(Duration::from_millis(3000));
    }
    let (tx, rx) = channel();
    let (input_tx, input_rx) = channel();
    ctrlc::set_handler(move || {
        let _ = tx.send(());
    }).expect("Failed to set Ctrl+C handler");
    thread::spawn(move || {
        loop {
            let mut inp = String::new();
            if io::stdin().read_line(&mut inp).is_err() {
                break;
            }
            if input_tx.send(inp).is_err() {
                break;
            }
        }
    });
    let mut rem: Vec<u8> = Vec::new();
    let mut rng = rand::rng();
    loop {
        clearscreen::clear().expect("failed to clear screen");
        println!("Please seperate using ',' or comma");   
        let sound_num = rng.random_range(1..=4);
        println!("{}", sound_num);
        rem.push(sound_num);
        for v in &rem {
            sound(*v);
        }
        let inp = loop {
            if rx.try_recv().is_ok() {
                sound(5);
                return Ok(());
            }
            match input_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(input) => break input,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Ok(()),
            }
        };
        let fulinp: Vec<u8> = inp.trim().split(',').map(|x| x.trim().parse::<u8>().map_err(io::Error::other)).collect::<io::Result<Vec<u8>>>()?;
        if fulinp != rem {
            sound(5);
            return Err(io::Error::other("Wrong input"));
        }
    }
}
