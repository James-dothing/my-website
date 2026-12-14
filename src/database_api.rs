use sqlx::{
    postgres::PgQueryResult,
    Row, Column,
    AssertSqlSafe,
    PgPool,
};

pub async fn create_table_safe(db: &PgPool, table_name: String, command: String) -> Result<(), sqlx::Error> {
    let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::TEXT").bind(table_name)
    .fetch_one(db).await?;

    if exists.is_none() {
        sqlx::query(AssertSqlSafe(command)).execute(db).await?;
        //AssertSqlSafe is forced here idk why
    }

    Ok(())
}

pub async fn execute(db: &PgPool, command: String) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(AssertSqlSafe(command)).execute(db).await
    //AssertSqlSafe is forced here idk why
}

pub async fn get_data(db: &PgPool,command: String) -> Result<Vec<Vec<(String, String)>>, sqlx::Error> {
    //make sure every collum is TEXT NOT NULL
    let rows = sqlx::query(AssertSqlSafe(command)).fetch_all(db).await?;
    //AssertSqlSafe is forced here idk why
    let mut result: Vec<Vec<(String, String)>> = Vec::new();

    for row in rows {
        let mut columns: Vec<(String, String)> = Vec::new();
        
        for (i, column) in row.columns().iter().enumerate() {
            let header = column.name().to_string();
            let value: String = row.try_get(i)?;
            columns.push((header, value));
        }
        result.push(columns);
    }
    Ok(result)
}

pub async fn get_row(db: &PgPool,table_name: String) -> Result<i64, sqlx::Error> {
    let total_rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT COUNT(*) FROM {}", table_name))).fetch_one(db).await?;
    //AssertSqlSafe is forced here idk why

    Ok(total_rows)
}