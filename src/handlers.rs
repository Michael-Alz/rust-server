use actix_web::{web, HttpResponse, Responder};

use crate::{
	models::{CreateUser, UpdateHours, User},
	state::AppState,
};

pub async fn get_users(app_state: web::Data<AppState>) -> impl Responder {
	let users = app_state
		.users
		.lock()
		.expect("users mutex poisoned")
		.clone();
	HttpResponse::Ok().json(users)
}

pub async fn get_user(
	app_state: web::Data<AppState>,
	path: web::Path<u32>,
) -> impl Responder {
	let id = path.into_inner();
	let maybe_user = app_state
		.users
		.lock()
		.expect("users mutex poisoned")
		.iter()
		.find(|u| u.id == id)
		.cloned();

	match maybe_user {
		Some(user) => HttpResponse::Ok().json(user),
		None => HttpResponse::NotFound().body("User not found"),
	}
}

pub async fn delete_all_users(app_state: web::Data<AppState>) -> impl Responder {
	{
		let mut users = app_state
			.users
			.lock()
			.expect("users mutex poisoned");
		users.clear();
	}
	{
		let mut next_id = app_state
			.next_id
			.lock()
			.expect("next_id mutex poisoned");
		*next_id = 1;
	}

	HttpResponse::Ok().json(Vec::<User>::new())
}

pub async fn create_user(
	app_state: web::Data<AppState>,
	payload: web::Json<CreateUser>,
) -> impl Responder {
	let name = payload
		.name
		.as_deref()
		.map(str::trim)
		.filter(|s| !s.is_empty());

	if name.is_none() {
		return HttpResponse::BadRequest()
			.body("Name is required and must be a non-empty string");
	}

	let mut users = app_state
		.users
		.lock()
		.expect("users mutex poisoned");
	let mut next_id = app_state
		.next_id
		.lock()
		.expect("next_id mutex poisoned");

	let new_user = User {
		id: *next_id,
		name: name.unwrap().to_string(),
		hours_worked: 0,
	};
	*next_id += 1;
	users.push(new_user.clone());

	HttpResponse::Created().json(new_user)
}

pub async fn update_user(
	app_state: web::Data<AppState>,
	path: web::Path<u32>,
	payload: web::Json<CreateUser>,
) -> impl Responder {
	let id = path.into_inner();
	let mut users = app_state
		.users
		.lock()
		.expect("users mutex poisoned");

	match users.iter_mut().find(|u| u.id == id) {
		Some(user) => {
			if let Some(name) = payload
				.name
				.as_deref()
				.map(str::trim)
				.filter(|s| !s.is_empty())
			{
				user.name = name.to_string();
			}
			HttpResponse::Ok().json(user.clone())
		}
		None => HttpResponse::NotFound().body("User not found"),
	}
}

pub async fn update_hours(
	app_state: web::Data<AppState>,
	path: web::Path<u32>,
	payload: web::Json<UpdateHours>,
) -> impl Responder {
	let id = path.into_inner();
	let mut users = app_state
		.users
		.lock()
		.expect("users mutex poisoned");

	let Some(hours) = payload.hours_to_add else {
		return HttpResponse::BadRequest().body("Invalid hoursToAdd value");
	};

	match users.iter_mut().find(|u| u.id == id) {
		Some(user) => {
			user.hours_worked += hours;
			HttpResponse::Ok().json(user.clone())
		}
		None => HttpResponse::NotFound().body("User not found"),
	}
}

pub async fn delete_user(
	app_state: web::Data<AppState>,
	path: web::Path<u32>,
) -> impl Responder {
	let id = path.into_inner();
	let mut users = app_state
		.users
		.lock()
		.expect("users mutex poisoned");

	if let Some(index) = users.iter().position(|u| u.id == id) {
		let removed = users.remove(index);
		HttpResponse::Ok().json(removed)
	} else {
		HttpResponse::NotFound().body("User not found")
	}
}
