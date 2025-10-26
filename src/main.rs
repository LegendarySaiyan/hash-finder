use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use clap::Parser;
use hash_finder::ThreadPool;
use log::debug;
use sha2::{Digest, Sha256};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Number of trailing zeros to match
    #[arg(short = 'N', long, default_value_t = 1)]
    n: u32,

    /// Number of pairs to find
    #[arg(short = 'F', long, default_value_t = 1)]
    f: u32,

    /// Optional number of threads
    #[arg(short = 'T', long)]
    threads: Option<usize>,
}

fn find_hash(
    id: u64,
    sender: std::sync::mpsc::Sender<(u64, String)>,
    stop_flag: Arc<AtomicBool>,
    threads_total: i32,
    n_hex_zeros: usize,
) {
    let step = threads_total as u64;

    let suffix = "0".repeat(n_hex_zeros);

    let limit = i32::MAX as u64;

    let mut hasher = Sha256::new();
    let mut x = id;

    while x <= limit {
        match stop_flag.load(Ordering::Acquire) {
            true => break,
            false => {
                hasher.update(x.to_le_bytes());
                let digest = hasher.finalize_reset();

                let hex = hex::encode(digest);
                if hex.ends_with(&suffix) {
                    sender.send((x, hex)).unwrap()
                }

                if let Some(nx) = x.checked_add(step) {
                    x = nx;
                } else {
                    break;
                }
            }
        }
    }
}

fn main() {
    let args = Args::parse();

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let threads = {
        match args.threads {
            Some(threads) => threads,
            None => {
                let threads = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(1);
                (threads / 2).max(1)
            }
        }
    };
    debug!("numbers of threads: {}", threads);

    let stop_flag = Arc::new(AtomicBool::new(false));
    let (collector_sender, collector_receiver) = channel();

    let collector_receiver = Arc::new(Mutex::new(collector_receiver));
    let collections: Arc<Mutex<Vec<(u64, String)>>> = Arc::new(Mutex::new(vec![]));

    let reciever_clone = Arc::clone(&collector_receiver);
    let collections_clone = Arc::clone(&collections);
    let stop_flag_clone = Arc::clone(&stop_flag);

    let collector = std::thread::spawn(move || {
        let mut counter = 0;
        while counter < args.f {
            match reciever_clone.lock().unwrap().try_recv() {
                Err(_) => continue,
                Ok(message) => {
                    collections_clone.lock().unwrap().push(message);
                    counter += 1;
                    debug!("{} ouut of {}", counter, args.f);
                }
            }
        }
        stop_flag_clone.store(true, Ordering::Release);
    });

    let pool = ThreadPool::new(threads as usize);
    for id in 1..=threads {
        let stop_flag_clone = Arc::clone(&stop_flag);
        let tx = collector_sender.clone();
        pool.execute(move || {
            find_hash(
                id as u64,
                tx,
                stop_flag_clone,
                threads as i32,
                args.n as usize,
            )
        });
    }

    collector.join().unwrap();

    for elem in collections.lock().unwrap().iter() {
        println!("{}, {}", elem.0, elem.1);
    }
}
