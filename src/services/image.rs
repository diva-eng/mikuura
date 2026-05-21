use axum::extract::Multipart;
use image::ImageFormat;
use std::path::Path;
use uuid::Uuid;

use crate::errors::AppError;

pub struct SavedImage {
    pub filename: String,
    pub thumb_filename: Option<String>,
}

pub async fn save_image(
    data_dir: &Path,
    item_id: &str,
    max_size_mb: usize,
    mut multipart: Multipart,
) -> Result<SavedImage, AppError> {
    // Validate item_id is a UUID to prevent path traversal
    uuid::Uuid::parse_str(item_id)
        .map_err(|_| AppError::Conflict("Invalid item ID".to_string()))?;

    let images_root = data_dir.join("images");
    let dir = images_root.join(item_id);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::InternalError(e.into()))?;

    // Canonicalize and assert path is under images_root
    let canonical_dir = dir
        .canonicalize()
        .map_err(|e| AppError::InternalError(e.into()))?;
    let canonical_root = images_root
        .canonicalize()
        .map_err(|e| AppError::InternalError(e.into()))?;
    if !canonical_dir.starts_with(&canonical_root) {
        return Err(AppError::Conflict("Invalid image path".to_string()));
    }

    let max_size = max_size_mb * 1024 * 1024;

    let field = multipart
        .next_field()
        .await
        .map_err(|e| AppError::InternalError(e.into()))?
        .ok_or_else(|| AppError::Conflict("No file field found in multipart upload".to_string()))?;

    let content_type = field
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_string();

    let ext = match content_type.as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        other => {
            return Err(AppError::Conflict(format!(
                "Unsupported image type '{}'. Use JPEG, PNG, or WebP.",
                other
            )))
        }
    };

    let bytes = field
        .bytes()
        .await
        .map_err(|e| AppError::InternalError(e.into()))?;

    if bytes.len() > max_size {
        return Err(AppError::Conflict(format!(
            "Image too large ({}MB). Maximum is {}MB.",
            bytes.len() / 1024 / 1024,
            max_size_mb
        )));
    }

    // C2: validate file magic bytes match the declared Content-Type
    let detected = image::guess_format(&bytes).map_err(|_| {
        AppError::Conflict(
            "Unrecognized image format — file may be corrupt or not an image".to_string(),
        )
    })?;
    let expected = match ext {
        "png" => ImageFormat::Png,
        "webp" => ImageFormat::WebP,
        _ => ImageFormat::Jpeg,
    };
    if detected != expected {
        return Err(AppError::Conflict(format!(
            "File content does not match declared Content-Type '{}' — upload the correct format",
            content_type
        )));
    }

    let id = Uuid::new_v4().to_string();
    let filename = format!("{}.{}", id, ext);
    let path = dir.join(&filename);

    tokio::fs::write(&path, &bytes)
        .await
        .map_err(|e| AppError::InternalError(e.into()))?;

    let thumb_filename = generate_thumbnail(&bytes, &dir, &id, ext).ok();

    Ok(SavedImage {
        filename,
        thumb_filename,
    })
}

fn generate_thumbnail(bytes: &[u8], dir: &Path, id: &str, ext: &str) -> anyhow::Result<String> {
    let img = image::load_from_memory(bytes)?;
    let thumb = img.thumbnail(400, 400);

    let thumb_filename = format!("thumb_{}.{}", id, ext);
    let thumb_path = dir.join(&thumb_filename);

    match ext {
        "png" => thumb.save_with_format(&thumb_path, image::ImageFormat::Png)?,
        "webp" => thumb.save_with_format(&thumb_path, image::ImageFormat::WebP)?,
        _ => thumb.save_with_format(&thumb_path, image::ImageFormat::Jpeg)?,
    }

    Ok(thumb_filename)
}
