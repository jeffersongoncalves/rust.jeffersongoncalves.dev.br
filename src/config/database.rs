use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc"),
        )
        .add_connection(
            "postgres",
            ConnectionConfig::new(
                env.get::<String>("DATABASE_URL")
                    .unwrap_or_else(|| "postgres://postgres:postgres@localhost:5432/postgres".into()),
            ),
        )
        .apply_env(env);

    database
}
