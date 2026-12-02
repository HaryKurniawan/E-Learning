mod auth;
mod entities;
mod handlers;
mod seed;
mod state;

use axum::{
    http::{header, HeaderValue, Method},
    routing::{get, post},
    Router,
};
use sea_orm::{ConnectionTrait, Database, Schema, Statement};
use std::env;
use tower_http::cors::CorsLayer;

use entities::{
    article::Entity as Article, course::Entity as Course, saved_item::Entity as SavedItem,
    task::Entity as Task, user::Entity as User,
};
use handlers::{
    articles::{create::create_article, delete::delete_article, get::get_article, list::list_articles},
    auth::{login::login, logout::logout, me::me, register::register},
    courses::{
        create::create_course, delete::delete_course, get::get_course, list::list_courses,
        update::update_course,
    },
    health::health,
    saved::{list::list_saved, toggle::toggle_saved},
    tasks::{
        create::create_task, delete::delete_task, get::get_task, list::list_tasks,
        update::update_task,
    },
};
use state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt::init();

    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:root@localhost:5432/taskflow".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let jwt_secret =
        env::var("JWT_SECRET").unwrap_or_else(|_| "taskflow-dev-secret-change-me".to_string());

    let db = Database::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    let backend = db.get_database_backend();
    let schema = Schema::new(backend);

    let mut create_users = schema.create_table_from_entity(User);
    create_users.if_not_exists();
    db.execute(backend.build(&create_users))
        .await
        .expect("Failed to create users table");

    let mut create_tasks = schema.create_table_from_entity(Task);
    create_tasks.if_not_exists();
    db.execute(backend.build(&create_tasks))
        .await
        .expect("Failed to create tasks table");

    let mut create_courses = schema.create_table_from_entity(Course);
    create_courses.if_not_exists();
    db.execute(backend.build(&create_courses))
        .await
        .expect("Failed to create courses table");

    let mut create_articles = schema.create_table_from_entity(Article);
    create_articles.if_not_exists();
    db.execute(backend.build(&create_articles))
        .await
        .expect("Failed to create articles table");

    let mut create_saved = schema.create_table_from_entity(SavedItem);
    create_saved.if_not_exists();
    db.execute(backend.build(&create_saved))
        .await
        .expect("Failed to create saved_items table");

    db.execute(Statement::from_string(
        backend,
        "ALTER TABLE tasks ADD COLUMN IF NOT EXISTS user_id integer NOT NULL DEFAULT 0;",
    ))
    .await
    .expect("Failed to ensure user_id column on tasks");

    db.execute(Statement::from_string(
        backend,
        "ALTER TABLE users ADD COLUMN IF NOT EXISTS role varchar NOT NULL DEFAULT 'user';",
    ))
    .await
    .expect("Failed to ensure role column on users");

    seed::run(&db).await;

    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173".parse::<HeaderValue>().unwrap(),
            "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true);

    let app_state = AppState { db, jwt_secret };

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(me))
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route(
            "/api/tasks/:id",
            get(get_task)
                .put(update_task)
                .patch(update_task)
                .delete(delete_task),
        )
        .route("/api/courses", get(list_courses).post(create_course))
        .route(
            "/api/courses/:id",
            get(get_course)
                .put(update_course)
                .patch(update_course)
                .delete(delete_course),
        )
        .route("/api/articles", get(list_articles).post(create_article))
        .route(
            "/api/articles/:id",
            get(get_article).delete(delete_article),
        )
        .route("/api/saved", get(list_saved))
        .route("/api/saved/toggle", post(toggle_saved))
        .layer(cors)
        .with_state(app_state);

    let addr = format!("0.0.0.0:{port}");
    tracing::info!("Backend listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
