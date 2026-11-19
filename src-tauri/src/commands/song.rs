use tauri::{AppHandle, Manager, State};

use crate::{
    commands::blocking,
    database::Db,
    error::AppResult,
    models::{
        page::Page,
        song::{Song, SongTagPatch, SongTags},
    },
    services::song,
};

#[tauri::command]
pub async fn list_songs(
    db: State<'_, Db>,
    keyword: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> AppResult<Page<Song>> {
    let db = db.inner().clone();
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(50);

    blocking(move || song::list(&db, keyword.as_deref(), page, page_size)).await
}

#[tauri::command]
pub async fn list_all_songs(db: State<'_, Db>, keyword: Option<String>) -> AppResult<Vec<Song>> {
    let db = db.inner().clone();

    blocking(move || song::list_all(&db, keyword.as_deref())).await
}

/// 读取音频文件里的标签，供编辑表单回填。
#[tauri::command]
pub async fn get_song_tags(db: State<'_, Db>, song_id: i64) -> AppResult<SongTags> {
    let db = db.inner().clone();

    blocking(move || song::read_tags(&db, song_id)).await
}

/// 修改音频文件里的标签，直接写回源文件并同步数据库。
#[tauri::command]
pub async fn update_song_tags(
    app: AppHandle,
    db: State<'_, Db>,
    song_id: i64,
    tags: SongTagPatch,
) -> AppResult<Song> {
    let db = db.inner().clone();
    let cover_dir = app.path().app_data_dir()?.join("covers");

    blocking(move || song::update_tags(&db, &cover_dir, song_id, &tags)).await
}
