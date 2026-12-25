pub async fn new_question_template() -> String {
    template(
        "new-questions",
        include_str!("../../resources/prompts/new-questions.txt"),
    )
    .await
}

pub async fn fact_check_template() -> String {
    template("fact-check", include_str!("../../resources/prompts/fact-check.txt")).await
}

/// Reads the file on every request, so that the user can edit it without rebuilding the app.
async fn template(name: &str, built_in: &str) -> String {
    let path = laravel::config().app.resource_path(format!("prompts/{name}.txt"));

    match tokio::fs::read_to_string(&path).await {
        Ok(template) => template,
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "using the built-in prompt template");

            built_in.to_owned()
        }
    }
}
