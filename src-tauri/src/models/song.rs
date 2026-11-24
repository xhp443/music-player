use serde::{Deserialize, Serialize};

/// 多值艺术家字段的分隔符。
///
/// 音频标签仍以文本存放艺术家，分号是标签里的通行写法，
/// 也不会像 ID3v2.3 的 `/` 那样把 `AC/DC` 这类名字拆开。
pub const ARTIST_SEPARATOR: &str = "; ";

/// 拆分标签里的多值艺术家字段。
pub fn split_artist_names(value: &str) -> impl Iterator<Item = &str> {
    let separator = if value.contains(';') { ';' } else { ',' };

    value
        .split(separator)
        .map(str::trim)
        .filter(|artist| !artist.is_empty())
}

/// 已入库的歌曲。
#[derive(Debug, Clone, Serialize)]
pub struct Song {
    pub album: Option<String>,
    pub artist: Vec<String>,
    pub bit_depth: Option<i64>,
    pub bitrate: Option<i64>,
    pub channels: Option<i64>,
    pub cover_path: Option<String>,
    pub created_at: String,
    /// 时长（毫秒）
    pub duration_ms: Option<i64>,
    /// 文件最后修改时间（Unix 秒），用于增量扫描
    pub file_modified_at: i64,
    /// 文件大小（字节），用于增量扫描
    pub file_size: i64,
    pub folder_id: Option<i64>,
    pub id: i64,
    /// 歌词文件路径
    pub lyrics_path: Option<String>,
    pub path: String,
    pub quality: Option<String>,
    pub sample_rate: Option<i64>,
    pub title: String,
    pub track_number: Option<i64>,
    pub updated_at: String,
}

/// 待写入数据库的歌曲，由扫描流程组装。
#[derive(Debug)]
pub struct NewSong {
    pub album: Option<String>,
    pub artist: Vec<String>,
    pub bit_depth: Option<i64>,
    pub bitrate: Option<i64>,
    pub channels: Option<i64>,
    pub cover_path: Option<String>,
    pub duration_ms: Option<i64>,
    pub file_modified_at: i64,
    pub file_size: i64,
    pub folder_id: Option<i64>,
    pub lyrics_path: Option<String>,
    pub path: String,
    pub quality: Option<String>,
    pub sample_rate: Option<i64>,
    pub title: String,
    pub track_number: Option<i64>,
}

/// 增量扫描时用于判断文件是否变化的最小信息。
#[derive(Debug)]
pub struct SongFileState {
    pub file_modified_at: i64,
    pub file_size: i64,
    pub lyrics_path: Option<String>,
}

/// 音频文件里的可编辑标签，不含音频参数与文件状态。
#[derive(Debug, Default, Serialize)]
pub struct SongTags {
    pub album: Option<String>,
    pub album_artist: Option<String>,
    /// 多值标签，拆分后的艺术家列表
    pub artist: Vec<String>,
    pub comment: Option<String>,
    pub disk_number: Option<u32>,
    pub disk_total: Option<u32>,
    pub genre: Option<String>,
    pub lyrics: Option<String>,
    pub title: Option<String>,
    pub track_number: Option<u32>,
    pub track_total: Option<u32>,
    /// 年份或完整日期，例如 `2024`、`2024-06-03`
    pub year: Option<String>,
}

/// 标签补丁。字段缺省表示保持不变，传 `null` 表示删除该标签。
#[derive(Debug, Default, Deserialize)]
pub struct SongTagPatch {
    #[serde(default)]
    pub album: Patch<String>,
    #[serde(default)]
    pub album_artist: Patch<String>,
    /// 多值标签，写入时合成分号分隔的单个字符串
    #[serde(default)]
    pub artist: Patch<Vec<String>>,
    #[serde(default)]
    pub comment: Patch<String>,
    #[serde(default)]
    pub disk_number: Patch<u32>,
    #[serde(default)]
    pub disk_total: Patch<u32>,
    #[serde(default)]
    pub genre: Patch<String>,
    #[serde(default)]
    pub lyrics: Patch<String>,
    #[serde(default)]
    pub title: Patch<String>,
    #[serde(default)]
    pub track_number: Patch<u32>,
    #[serde(default)]
    pub track_total: Patch<u32>,
    #[serde(default)]
    pub year: Patch<String>,
}

/// 三态补丁：不修改 / 删除 / 覆盖。
///
/// `Option<T>` 无法区分「字段缺省」和「显式传 null」，这里单独定义。
/// 字段缺省时 serde 使用 [`Patch::Keep`]，显式 `null` 反序列化成 [`Patch::Clear`]。
#[derive(Debug, Default)]
pub enum Patch<T> {
    /// 不修改
    #[default]
    Keep,
    /// 删除该标签
    Clear,
    /// 覆盖为给定值
    Set(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Patch<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Set(value),
            None => Self::Clear,
        })
    }
}

impl<T: ToString> Patch<T> {
    /// 转成文本补丁。数字标签在 lofty 里同样以文本存放，统一按文本写入。
    pub fn to_text(&self) -> Patch<String> {
        match self {
            Self::Keep => Patch::Keep,
            Self::Clear => Patch::Clear,
            Self::Set(value) => Patch::Set(value.to_string()),
        }
    }
}

impl Patch<Vec<String>> {
    /// 多值标签合并成单个值。
    pub fn to_joined(&self) -> Patch<String> {
        match self {
            Self::Keep => Patch::Keep,
            Self::Clear => Patch::Clear,
            Self::Set(values) => Patch::Set(
                values
                    .iter()
                    .map(|value| value.trim())
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
                    .join(ARTIST_SEPARATOR),
            ),
        }
    }
}
