use std::sync::Mutex;

use crate::models::User;

pub struct AppState {
	pub users: Mutex<Vec<User>>,
	pub next_id: Mutex<u32>,
}

impl AppState {
	pub fn new() -> Self {
		Self {
			users: Mutex::new(Vec::new()),
			next_id: Mutex::new(1),
		}
	}
}
