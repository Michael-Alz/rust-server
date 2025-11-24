mod handlers;
mod models;
mod state;

use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
	env_logger::init();

	// Initialize shared state
	let app_state = web::Data::new(AppState::new());

	// Run server on port 5006 to align with frontend Rust endpoint
	HttpServer::new(move || {
		let cors = Cors::default()
			.allow_any_origin()
			.allow_any_header()
			.allow_any_method();

		App::new()
			.wrap(Logger::default())
			.wrap(cors)
			.app_data(app_state.clone())
			.service(
				web::scope("/users")
					.route("", web::get().to(handlers::get_users))
					.route("", web::post().to(handlers::create_user))
					.route("", web::delete().to(handlers::delete_all_users))
					.route("/{id}", web::get().to(handlers::get_user))
					.route("/{id}", web::put().to(handlers::update_user))
					.route("/{id}", web::patch().to(handlers::update_hours))
					.route("/{id}", web::delete().to(handlers::delete_user)),
			)
	})
	.bind(("0.0.0.0", 5006))?
	.run()
	.await
}
