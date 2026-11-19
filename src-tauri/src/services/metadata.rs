use std::{
    fs,
    path::{Path, PathBuf},
};

use lofty::{
    config::WriteOptions,
    picture::{MimeType, PictureType},
    prelude::*,
    tag::{ItemKey, Tag, items::Timestamp},
};

use crate::{
    audio,
    error::{AppError, AppResult},
    models::song::{Patch, SongTagPatch, SongTags},
};

/// 从音频文件里解析出的标签信息（不包含文件系统状态）。
#[derive(Debug, Default)]
pub struct TrackTags {
    pub album: Option<String>,
    pub artist: Option<String>,
    pub bit_depth: Option<i64>,
    pub bitrate: Option<i64>,
    pub channels: Option<i64>,
    pub cover_path: Option<String>,
    pub duration_ms: Option<i64>,
    pub quality: Option<String>,
    pub sample_rate: Option<i64>,
    pub title: String,
    pub track_number: Option<i64>,
}

/// 读取音频文件的标签、音频参数与封面。
pub fn read(path: &Path, cover_dir: &Path) -> AppResult<TrackTags> {
    let tagged_file = lofty::read_from_path(path)
        .map_err(|error| AppError::Metadata(format!("{}：{error}", path.display())))?;

    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());
    let properties = tagged_file.properties();

    let title = tag
        .and_then(|tag| tag.title())
        .map(|title| title.trim().to_owned())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| fallback_title(path));

    let sample_rate = properties.sample_rate().map(i64::from);
    let bit_depth = properties.bit_depth().map(i64::from);

    Ok(TrackTags {
        album: tag
            .and_then(|tag| tag.album())
            .map(|album| album.into_owned()),
        artist: tag
            .and_then(|tag| tag.artist())
            .map(|artist| artist.into_owned()),
        bit_depth,
        bitrate: properties.audio_bitrate().map(i64::from),
        channels: properties.channels().map(i64::from),
        cover_path: tag.and_then(|tag| save_cover(tag, cover_dir)),
        duration_ms: Some(properties.duration().as_millis() as i64),
        quality: audio::detect_quality(path, sample_rate, bit_depth),
        sample_rate,
        title,
        track_number: tag.and_then(|tag| tag.track()).map(i64::from),
    })
}

/// 读取标签里的文本值，去掉首尾空白，空字符串按不存在处理。
fn tag_text(tag: &Tag, key: ItemKey) -> Option<String> {
    tag.get_string(key)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// 读取标签里的数字值。部分格式会写成 `3/12`，取斜杠前的部分。
fn tag_number(tag: &Tag, key: ItemKey) -> Option<u32> {
    tag.get_string(key)
        .and_then(|value| value.split('/').next())
        .map(str::trim)
        .and_then(|value| value.parse().ok())
}

/// 读取全部艺术家。
///
/// 多值标签会逐条返回；只有一个值时按逗号拆分，与数据库里的存储方式保持一致。
fn tag_artists(tag: &Tag) -> Vec<String> {
    tag.get_strings(ItemKey::TrackArtist)
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .filter(|artist| !artist.is_empty())
        .map(str::to_owned)
        .collect()
}

/// 读取音频文件里的可编辑标签，供编辑表单回填。
pub fn read_tags(path: &Path) -> AppResult<SongTags> {
    let tagged_file = lofty::read_from_path(path)
        .map_err(|error| AppError::Metadata(format!("{}：{error}", path.display())))?;

    let Some(tag) = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
    else {
        return Ok(SongTags::default());
    };

    Ok(SongTags {
        album: tag_text(tag, ItemKey::AlbumTitle),
        album_artist: tag_text(tag, ItemKey::AlbumArtist),
        artist: tag_artists(tag),
        comment: tag_text(tag, ItemKey::Comment),
        disk_number: tag_number(tag, ItemKey::DiscNumber),
        disk_total: tag_number(tag, ItemKey::DiscTotal),
        genre: tag_text(tag, ItemKey::Genre),
        lyrics: tag_text(tag, ItemKey::UnsyncLyrics).or_else(|| tag_text(tag, ItemKey::Lyrics)),
        title: tag_text(tag, ItemKey::TrackTitle),
        track_number: tag_number(tag, ItemKey::TrackNumber),
        track_total: tag_number(tag, ItemKey::TrackTotal),
        year: tag.date().map(|date| date.to_string()),
    })
}

/// 把标签补丁写回音频文件。
///
/// 只改动补丁里给出的字段，其余标签保持原样；文件原本没有标签时按格式新建一个。
pub fn write_tags(path: &Path, patch: &SongTagPatch) -> AppResult<()> {
    let mut tagged_file = lofty::read_from_path(path)
        .map_err(|error| AppError::Metadata(format!("{}：{error}", path.display())))?;

    if !tagged_file.contains_tag() {
        let tag_type = tagged_file.primary_tag_type();
        tagged_file.insert_tag(Tag::new(tag_type));
    }

    let tag = tagged_file
        .primary_tag_mut()
        .ok_or_else(|| AppError::Metadata(format!("{}：该格式不支持写入标签", path.display())))?;

    write_text(tag, ItemKey::TrackTitle, &patch.title);
    write_text(tag, ItemKey::TrackArtist, &patch.artist.to_joined());
    write_text(tag, ItemKey::AlbumTitle, &patch.album);
    write_text(tag, ItemKey::AlbumArtist, &patch.album_artist);
    write_text(tag, ItemKey::Genre, &patch.genre);
    write_text(tag, ItemKey::Comment, &patch.comment);
    write_lyrics(tag, &patch.lyrics);

    write_text(tag, ItemKey::TrackNumber, &patch.track_number.to_text());
    write_text(tag, ItemKey::TrackTotal, &patch.track_total.to_text());
    write_text(tag, ItemKey::DiscNumber, &patch.disk_number.to_text());
    write_text(tag, ItemKey::DiscTotal, &patch.disk_total.to_text());

    write_year(tag, &patch.year)?;

    tagged_file
        .save_to_path(path, WriteOptions::default())
        .map_err(|error| AppError::Metadata(format!("{}：{error}", path.display())))?;

    Ok(())
}

/// 按补丁写入文本标签：`Keep` 不动，`Clear` 或空串删除，`Set` 覆盖。
fn write_text(tag: &mut Tag, key: ItemKey, patch: &Patch<String>) {
    match patch {
        Patch::Keep => {}
        Patch::Clear => tag.remove_key(key),
        Patch::Set(value) => {
            let value = value.trim();

            if value.is_empty() {
                tag.remove_key(key);
            } else {
                tag.insert_text(key, value.to_owned());
            }
        }
    }
}

/// 写入歌词。
///
/// ID3v2 只有 `USLT`（对应 [`ItemKey::UnsyncLyrics`]）一个标准歌词帧，`ItemKey::Lyrics`
/// 在该格式下没有对应帧会被丢弃；Vorbis / MP4 等两种键都能映射，优先写 `UnsyncLyrics`。
fn write_lyrics(tag: &mut Tag, patch: &Patch<String>) {
    match patch {
        Patch::Keep => {}
        Patch::Clear => {
            tag.remove_key(ItemKey::UnsyncLyrics);
            tag.remove_key(ItemKey::Lyrics);
        }
        Patch::Set(value) => {
            let value = value.trim();

            tag.remove_key(ItemKey::UnsyncLyrics);
            tag.remove_key(ItemKey::Lyrics);

            if value.is_empty() {
                return;
            }

            // 少数格式只认 Lyrics，写入失败时退回去再试一次
            let text = value.to_owned();

            if !tag.insert_text(ItemKey::UnsyncLyrics, text.clone()) {
                tag.insert_text(ItemKey::Lyrics, text);
            }
        }
    }
}

/// 写入年份。支持 `2024` 与 `2024-06-03` 两种写法，其余格式视为非法输入。
fn write_year(tag: &mut Tag, patch: &Patch<String>) -> AppResult<()> {
    match patch {
        Patch::Keep => Ok(()),
        Patch::Clear => {
            tag.remove_date();

            Ok(())
        }
        Patch::Set(value) => {
            let value = value.trim();

            if value.is_empty() {
                tag.remove_date();

                return Ok(());
            }

            let timestamp: Timestamp = value.parse().map_err(|_| {
                AppError::message(format!(
                    "年份格式不正确：{value}，请使用 2024 或 2024-06-03"
                ))
            })?;

            tag.set_date(timestamp);

            Ok(())
        }
    }
}

/// 查找与音频文件同名的歌词文件（`.lrc`，不区分大小写）。
pub fn find_lyrics(path: &Path) -> Option<PathBuf> {
    let directory = path.parent()?;
    let stem = path.file_stem()?.to_string_lossy();

    fs::read_dir(directory)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|candidate| {
            candidate.is_file()
                && candidate.file_stem().is_some_and(|candidate| {
                    candidate.to_string_lossy().eq_ignore_ascii_case(&stem)
                })
                && candidate
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("lrc"))
        })
}

/// 文件名兜底标题（取文件名去掉扩展名）。
fn fallback_title(path: &Path) -> String {
    path.file_stem().map_or_else(
        || "未知标题".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// 保存内嵌封面到缓存目录，返回封面路径。
///
/// 封面按内容哈希命名，相同图片只会保存一份；保存失败不影响歌曲入库。
fn save_cover(tag: &lofty::tag::Tag, cover_dir: &Path) -> Option<String> {
    let picture = tag
        .pictures()
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| tag.pictures().first())?;

    let data = picture.data();
    let extension = picture
        .mime_type()
        .and_then(mime_extension)
        .unwrap_or_else(|| guess_extension(data));

    let cover_path = cover_dir.join(format!("{:016x}.{extension}", fnv1a(data)));

    if !cover_path.exists() {
        let saved = fs::create_dir_all(cover_dir).and_then(|()| fs::write(&cover_path, data));

        if let Err(error) = saved {
            log::warn!("封面保存失败（{}）：{error}", cover_path.display());

            return None;
        }
    }

    Some(cover_path.to_string_lossy().into_owned())
}

/// 图片 MIME 类型对应的扩展名。
fn mime_extension(mime: &MimeType) -> Option<&'static str> {
    match mime {
        MimeType::Bmp => Some("bmp"),
        MimeType::Gif => Some("gif"),
        MimeType::Jpeg => Some("jpg"),
        MimeType::Png => Some("png"),
        MimeType::Tiff => Some("tiff"),
        _ => None,
    }
}

/// 标签里缺少 MIME 时，通过文件头猜测图片格式。
fn guess_extension(data: &[u8]) -> &'static str {
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "jpg";
    }

    if data.starts_with(b"\x89PNG\r\n\x1A\n") {
        return "png";
    }

    if data.starts_with(b"GIF8") {
        return "gif";
    }

    "jpg"
}

/// FNV-1a 哈希：跨进程、跨版本稳定，适合用作封面文件名。
fn fnv1a(data: &[u8]) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

    data.iter().fold(FNV_OFFSET_BASIS, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}
