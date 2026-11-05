use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
use surrealdb::{
    Surreal,
    engine::local::Db,
    opt::Resource,
    types::{RecordId, RecordIdKey, SurrealValue, ToSql},
};

/// Server-side Todo
#[cfg(feature = "ssr")]
#[derive(Debug, SurrealValue)]
pub struct Todo {
    pub id: RecordId,
    pub title: String,
}

/// Client-side Todo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoResponse {
    pub id: String,
    pub title: String,
}

// Convert RecordId to String so the client doesn't have to depend on surrealdb
#[cfg(feature = "ssr")]
impl From<Todo> for TodoResponse {
    fn from(todo: Todo) -> Self {
        let id = match todo.id.key {
            RecordIdKey::String(key) => key,
            other => other.to_sql(),
        };

        Self {
            id,
            title: todo.title,
        }
    }
}

// Endpoints need to be specified to ensure they match across ssr/csr builds
#[server(endpoint = "add_todo")]
pub async fn add_todo(title: String) -> Result<(), ServerFnError> {
    let db = expect_context::<Surreal<Db>>();

    db.query(
        r#"
        CREATE todo CONTENT {
            title: $title,
        }
        "#,
    )
    .bind(("title", title))
    .await?
    .check()?;

    Ok(())
}

#[server(endpoint = "delete_todo")]
pub async fn delete_todo(id: String) -> Result<(), ServerFnError> {
    let db = expect_context::<Surreal<Db>>();

    match RecordId::parse_simple(format!("todo:{}", id).as_str()) {
        Ok(id) => {
            db.delete(Resource::from(id)).await?;
            Ok(())
        }
        Err(e) => Err(ServerFnError::new(e.to_string())),
    }
}

#[server(endpoint = "get_todos")]
pub async fn get_todos() -> Result<Vec<TodoResponse>, ServerFnError> {
    let db = expect_context::<Surreal<Db>>();

    let todos: Vec<Todo> = db.select("todo").await?;
    let todos_res = todos.into_iter().map(TodoResponse::from).collect();

    Ok(todos_res)
}
