use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use crate::db::Database;

pub fn start_cleanup_timer(db: Arc<Database>, retention: Arc<AtomicI64>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(600)); // 10 min
        let days = retention.load(Ordering::Relaxed);
        if days > 0 {
            if let Err(e) = db.cleanup_expired(days) {
                eprintln!("Cleanup error: {}", e);
            }
        }
    });
}
