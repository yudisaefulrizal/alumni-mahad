use std::io::Cursor;
use std::path::Path;

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    Json,
};
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, GenericImageView};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    auth::{AppState, AuthUser},
    error::{AppError, AppResult},
};

const MAX_IMAGE_WIDTH: u32 = 1920;
const JPEG_QUALITY: u8 = 85;
const UPLOAD_DIR: &str = "data/uploads";

#[derive(Debug, Serialize, ToSchema)]
pub struct UploadImageResponse {
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/uploads/image",
    tag = "Media Upload",
    responses((status = 201, description = "Foto berhasil diskalakan (maks lebar 1920px) dan dikonversi ke JPEG", body = UploadImageResponse))
)]
pub async fn upload_image(
    State(_state): State<AppState>,
    _auth: AuthUser,
    mut multipart: Multipart,
) -> AppResult<(StatusCode, Json<UploadImageResponse>)> {
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::bad_request(format!("Gagal membaca data upload: {e}")))?
    {
        let name = field.name().unwrap_or("");
        if name == "file" || name == "image" || file_bytes.is_none() {
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::bad_request(format!("Gagal membaca file: {e}")))?;
            if !data.is_empty() {
                file_bytes = Some(data.to_vec());
                break;
            }
        }
    }

    let raw = file_bytes.ok_or_else(|| AppError::bad_request("File foto wajib disertakan"))?;

    let decoded = image::load_from_memory(&raw)
        .map_err(|_| AppError::bad_request("Format file bukan gambar yang valid"))?;

    let (orig_w, _orig_h) = decoded.dimensions();
    let processed = if orig_w > MAX_IMAGE_WIDTH {
        decoded.resize(MAX_IMAGE_WIDTH, u32::MAX, FilterType::Lanczos3)
    } else {
        decoded
    };

    let (final_w, final_h) = processed.dimensions();
    let rgb = processed.to_rgb8();

    let mut jpeg_buf = Cursor::new(Vec::new());
    let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, JPEG_QUALITY);
    encoder
        .encode_image(&rgb)
        .map_err(|e| AppError::Internal(format!("Gagal mengonversi ke JPEG: {e}")))?;

    std::fs::create_dir_all(Path::new(UPLOAD_DIR))
        .map_err(|e| AppError::Internal(format!("Gagal membuat direktori upload: {e}")))?;

    let filename = format!("{}.jpg", Uuid::new_v4());
    let filepath = Path::new(UPLOAD_DIR).join(&filename);
    std::fs::write(&filepath, jpeg_buf.into_inner())
        .map_err(|e| AppError::Internal(format!("Gagal menyimpan file JPEG: {e}")))?;

    Ok((
        StatusCode::CREATED,
        Json(UploadImageResponse {
            url: format!("/uploads/{filename}"),
            width: final_w,
            height: final_h,
            format: "jpeg".to_string(),
        }),
    ))
}
