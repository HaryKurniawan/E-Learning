use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder};
use serde::Deserialize;

use crate::{
    auth::AuthUser,
    entities::course::{self, Entity as Course},
    handlers::{
        courses::validate_category,
        error::{err_response, ApiResult},
    },
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CourseQuery {
    pub category: Option<String>,
    pub q: Option<String>,
}

pub async fn list_courses(
    _auth_user: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<CourseQuery>,
) -> ApiResult<Json<Vec<course::Model>>> {
    let mut select = Course::find();

    if let Some(category) = query
        .category
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && *c != "All")
    {
        validate_category(category)?;
        select = select.filter(course::Column::Category.eq(category));
    }

    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        select = select.filter(
            Condition::any()
                .add(course::Column::Title.like(&pattern))
                .add(course::Column::Instructor.like(&pattern))
                .add(course::Column::Description.like(&pattern)),
        );
    }

    let courses = select
        .order_by_desc(course::Column::UpdatedAt)
        .order_by_desc(course::Column::Id)
        .all(&state.db)
        .await
        .map_err(|e| err_response(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(courses))
}
