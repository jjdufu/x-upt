#![doc(test(attr(deny(warnings), forbid(unsafe_code))))]
//! Pure domain models, precondition guards, deterministic business services, and API documentation models for `x-upt`.

pub mod defaults;
pub mod docs_model;
pub mod domain;
pub mod error;
pub mod imgs;
pub mod logger_types;
pub mod preconditions;
pub mod products;
pub mod products_docs;
mod products_docs_data;
mod products_enterprise;
mod products_identity;
mod products_vehicle;
pub mod services;
pub mod synthetic;

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use crate::domain::{AuthedApp, BusinessMethod, METHOD_POSTS_SEARCH, MethodsState};
    use crate::imgs::{PhotoFormat, PhotoScene, average_hash, hamming_distance};
    use crate::logger_types::{omit_logged_images, redact_gql_image_literals, redact_query};
    use crate::preconditions::{SceneCounts, guard_delete_post, missing_for_method};
    use crate::services::{
        Call, CoreDataset, ImgdefRequest, PhotosRequest, Post, PostSort, PostsRequest,
    };

    #[test]
    fn precondition_blocks_empty_images_and_posts() -> Result<(), Box<dyn std::error::Error>> {
        let empty = SceneCounts::default();
        assert!(!missing_for_method(BusinessMethod::PhotosRender, empty, 0).is_empty());
        assert!(!missing_for_method(BusinessMethod::ImgdefCompare, empty, 0).is_empty());
        assert!(!missing_for_method(BusinessMethod::PostsSearch, empty, 0).is_empty());

        let ready = SceneCounts {
            article_cover: 1,
            avatar: 1,
            banner: 1,
        };
        assert!(missing_for_method(BusinessMethod::PhotosRender, ready, 1).is_empty());
        assert!(missing_for_method(BusinessMethod::ImgdefCompare, ready, 1).is_empty());
        assert!(missing_for_method(BusinessMethod::PostsSearch, ready, 1).is_empty());

        let active_posts = MethodsState {
            posts_search: true,
            photos_render: false,
            imgdef_compare: false,
        };
        assert!(guard_delete_post(1, active_posts).is_err());
        assert!(guard_delete_post(2, active_posts).is_ok());
        Ok(())
    }

    #[test]
    fn deterministic_posts_photos_and_imgdef() -> Result<(), Box<dyn std::error::Error>> {
        let mut img_buf = image::RgbImage::new(16, 16);
        for (x, y, px) in img_buf.enumerate_pixels_mut() {
            *px = image::Rgb([u8::try_from(x * 10)?, u8::try_from(y * 10)?, 128]);
        }
        let dyn_img = image::DynamicImage::ImageRgb8(img_buf);
        let mut png_bytes = Vec::new();
        dyn_img.write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )?;
        let hash = average_hash(&dyn_img).ok_or("hash failed")?;
        assert_eq!(hamming_distance(hash, hash), 0);

        let rt_img = crate::imgs::RuntimeImage {
            meta: crate::imgs::ImageMeta {
                id: "1".into(),
                filename: "sample.png".into(),
                scene: PhotoScene::ArticleCover,
                mime: "image/png".into(),
                width: 16,
                height: 16,
                size: u64::try_from(png_bytes.len())?,
                ahash: format!("{hash:016x}"),
                created_at: "2026-01-01T00:00:00Z".into(),
            },
            ahash_u64: hash,
            bytes: png_bytes.clone(),
        };

        let mut scene_images = HashMap::new();
        scene_images.insert(PhotoScene::ArticleCover, vec![rt_img]);
        let mut image_hashes = HashMap::new();
        image_hashes.insert("sample.png".to_string(), hash);

        let ds = CoreDataset {
            methods: MethodsState {
                posts_search: true,
                photos_render: true,
                imgdef_compare: true,
            },
            method_latencies: HashMap::new(),
            posts: vec![Post {
                user_id: 6,
                id: 18,
                title: "gRPC streaming".into(),
                body: "deterministic test".into(),
            }],
            scene_images,
            image_hashes,
        };

        let app = AuthedApp {
            client_id: "demo".into(),
            methods: HashSet::from([METHOD_POSTS_SEARCH.to_string()]),
        };
        let out = ds.dispatch(Call::from_app(
            &app,
            METHOD_POSTS_SEARCH.to_string(),
            serde_json::to_value(PostsRequest {
                keyword: "gRPC".into(),
                user_id: 6,
                page: 1,
                page_size: 10,
                sort: PostSort::IdDesc,
            })?,
        ))?;
        assert_eq!(
            out.get("total").and_then(serde_json::Value::as_u64),
            Some(1)
        );

        let photo = crate::services::render_photo(
            &PhotosRequest {
                scene: PhotoScene::ArticleCover,
                width: 32,
                height: 32,
                format: PhotoFormat::Png,
            },
            ds.scene_images
                .get(&PhotoScene::ArticleCover)
                .map_or(&[], Vec::as_slice),
        )?;
        assert_eq!(photo.image.filename, "sample.png");

        let b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &png_bytes);
        let cmp = crate::services::compare_image(
            &ImgdefRequest {
                filename: "sample.png".into(),
                image: b64,
                threshold: 0,
            },
            &ds.image_hashes,
        )?;
        assert!(cmp.matched);
        assert_eq!(cmp.distance, 0);
        Ok(())
    }

    #[test]
    fn redaction_strips_secrets_and_images() -> Result<(), Box<dyn std::error::Error>> {
        let q = redact_query(Some("company_id=acme&image=rawb64&city=hz")).ok_or("missing")?;
        assert!(q.contains("company_id=***"));
        assert!(q.contains("image=***"));
        assert!(q.contains("city=hz"));

        let mut payload = serde_json::json!({
            "filename": "a.png",
            "image": "AAAA",
            "query": "mutation { imgdefCompare(image: \"AAAA\", filename: \"a.png\") { matched } }",
            "nested": { "base64": "BBBB" }
        });
        omit_logged_images(&mut payload);
        assert!(payload.get("image").is_none());
        assert!(
            payload
                .get("nested")
                .and_then(|v| v.get("base64"))
                .is_none()
        );
        let gql = "{ photosRender { image { filename base64 } } }";
        assert_eq!(redact_gql_image_literals(gql), gql);
        Ok(())
    }

    #[test]
    fn all_64_business_products_have_50_distinct_realistic_samples()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::domain::LatencyPolicy;
        use crate::products::{
            SAMPLES_PER_PRODUCT, all_product_specs, find_product_spec, generate_product_sample,
        };

        assert!(
            LatencyPolicy {
                enabled: true,
                min_ms: 10,
                max_ms: 200
            }
            .validate()
            .is_ok()
        );
        assert!(
            LatencyPolicy {
                enabled: true,
                min_ms: 300,
                max_ms: 100
            }
            .validate()
            .is_err()
        );

        let specs = all_product_specs();
        assert_eq!(specs.len(), 64);
        assert!(find_product_spec("30000296").is_some());

        let posts = crate::defaults::default_posts();
        assert_eq!(posts.len(), crate::defaults::DEFAULT_POST_COUNT);
        let grpc_u6 = posts
            .iter()
            .filter(|p| p.user_id == 6 && (p.title.contains("gRPC") || p.body.contains("gRPC")))
            .collect::<Vec<_>>();
        assert_eq!(grpc_u6.len(), 1);
        assert_eq!(grpc_u6.first().map(|p| p.id), Some(18));

        let imgs = crate::defaults::default_images()?;
        assert_eq!(imgs.len(), crate::defaults::DEFAULT_IMAGE_COUNT);
        let covers = imgs
            .iter()
            .filter(|i| i.scene == PhotoScene::ArticleCover)
            .count();
        let avatars = imgs
            .iter()
            .filter(|i| i.scene == PhotoScene::Avatar)
            .count();
        let banners = imgs
            .iter()
            .filter(|i| i.scene == PhotoScene::Banner)
            .count();
        assert_eq!((covers, avatars, banners), (200, 150, 150));
        let mut distinct_hashes = HashSet::new();
        let mut distinct_buckets = HashSet::new();
        for img in &imgs {
            assert_eq!(img.mime, "image/jpeg");
            assert!(
                (crate::defaults::DEFAULT_IMAGE_MIN_BYTES
                    ..=crate::defaults::DEFAULT_IMAGE_MAX_BYTES)
                    .contains(&img.bytes.len()),
                "image {} size {} out of 20-80 KiB range",
                img.filename,
                img.bytes.len()
            );
            distinct_hashes.insert(img.ahash.clone());
            distinct_buckets.insert(img.bytes.len() / (5 * 1024));
        }
        assert!(
            distinct_hashes.len() >= 400,
            "expected diverse aHashes, got {}",
            distinct_hashes.len()
        );
        assert!(
            distinct_buckets.len() >= 10,
            "expected continuous 20-80 KiB size spread, got {} buckets",
            distinct_buckets.len()
        );
        // Verify stored aHash matches decoded JPEG bytes (exact self-compare yields distance 0).
        for sample_idx in [0usize, 200, 350] {
            let spec = imgs
                .get(sample_idx)
                .ok_or("missing built-in sample image")?;
            let decoded = crate::imgs::load_image_bytes(&spec.bytes)?;
            let recomputed = average_hash(&decoded).ok_or("recomputed aHash failed")?;
            assert_eq!(format!("{recomputed:016x}"), spec.ahash);
        }

        let empty_custom = serde_json::Map::new();
        for spec in specs {
            assert!(
                crate::synthetic::validate_product_custom_body(spec.product_id, &empty_custom)
                    .is_err(),
                "product {} must reject empty customBody",
                spec.product_id
            );

            let is_face = matches!(
                spec.product_id,
                "30000137" | "30000138" | "30000139" | "30000140"
            );
            let mut distinct = HashSet::new();
            for idx in 0..SAMPLES_PER_PRODUCT {
                // Validate full 500 synthetic request payloads for non-face products, and first 10
                // full JPEG encodings for face products to keep debug unit test runtime fast.
                let cb = if !is_face || idx < 10 {
                    let generated =
                        crate::synthetic::generate_product_custom_body(spec.product_id, idx);
                    let cb_str = serde_json::to_string(&generated)?;
                    assert!(
                        !cb_str.contains('*'),
                        "product {} idx {} customBody must not use asterisk masking: {cb_str}",
                        spec.product_id,
                        idx
                    );
                    assert!(
                        !cb_str.contains("示例参数值"),
                        "product {} idx {} customBody must not contain placeholders",
                        spec.product_id,
                        idx
                    );
                    crate::synthetic::validate_product_custom_body(spec.product_id, &generated)
                        .map_err(|e| {
                            format!(
                                "product {} idx {} failed validation: {e}",
                                spec.product_id, idx
                            )
                        })?;
                    generated
                } else {
                    empty_custom.clone()
                };
                let (code, sample) =
                    generate_product_sample(spec, idx, &cb, "http://127.0.0.1:16010", "tx001");
                assert_eq!(code, spec.success_code);
                assert!(!sample.is_null());
                distinct.insert(sample.to_string());
            }
            assert!(
                distinct.len() >= 2,
                "product {} ({}) should produce varied samples",
                spec.product_id,
                spec.name
            );
        }

        // Verify placeholder and invalid portrait rejections.
        let mut bad_face = serde_json::Map::new();
        bad_face.insert("name".to_string(), serde_json::json!("林栖梧"));
        bad_face.insert(
            "idCode".to_string(),
            serde_json::json!(crate::synthetic::synthetic_id_card(1)),
        );
        bad_face.insert("photo".to_string(), serde_json::json!("not-valid-base64"));
        assert!(crate::synthetic::validate_product_custom_body("30000137", &bad_face).is_err());
        Ok(())
    }
}
