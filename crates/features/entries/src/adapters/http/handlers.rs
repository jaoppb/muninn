//! The endpoints of a kind: the path and the words of each, around what `serve` does.

macro_rules! item_handlers {
    (
        service: $service:ty,
        wire: $create:ident, $rename:ident, $resource:ident, $list:ident, $query:ident,
        paths: $all:literal, $one:literal, $renaming:literal, $archiving:literal,
            $unarchiving:literal, $redrawing:literal, $tinting:literal,
        operations: $listing:literal, $creating:literal, $getting:literal, $rename_id:literal,
            $archive_id:literal, $unarchive_id:literal, $icon_id:literal,
            $color_id:literal,
        docs: $list_doc:literal, $create_doc:literal, $get_doc:literal, $rename_doc:literal,
            $archive_doc:literal, $unarchive_doc:literal, $icon_doc:literal,
            $color_doc:literal,
        words: $the:literal, $now:literal, $new:literal,
        codes: $already:literal, $not:literal $(,)?
    ) => {
        #[doc = $list_doc]
        #[utoipa::path(
            get,
            path = $all,
            operation_id = $listing,
            params($query),
            responses(
                (status = 200, description = "One page", body = $list),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn list(
            State(service): State<Arc<$service>>,
            actor: Actor,
            asked: Result<Query<$query>, QueryRejection>,
        ) -> Result<Json<$list>, Failure> {
            let page = serve::list(&service, actor, asked).await?;
            Ok(Json($list::from(&page)))
        }

        #[doc = $create_doc]
        #[utoipa::path(
            post,
            path = $all,
            operation_id = $creating,
            request_body = $create,
            responses(
                (status = 201, description = $new, body = $resource),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
                (status = 409, description = "`name_taken` or `already_exists`", body = ErrorBody),
                (status = 413, description = "`payload_too_large`", body = ErrorBody),
                (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
                (status = 422, description = "`invalid_name`, `unknown_icon` or `unknown_color`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn create(
            State(service): State<Arc<$service>>,
            caller: Caller,
            body: Result<Json<$create>, JsonRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::create(&service, caller, read(body)?.into()).await?;
            let headers = AppendHeaders([(header::LOCATION, serve::location(&item))]);
            Ok((StatusCode::CREATED, headers, answer::<_, $resource>(&item)))
        }

        #[doc = $get_doc]
        #[utoipa::path(
            get,
            path = $one,
            operation_id = $getting,
            params(("id" = String, Path, description = $the)),
            responses(
                (status = 200, description = $the, body = $resource),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 404, description = "`not_found`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn get(
            State(service): State<Arc<$service>>,
            actor: Actor,
            path: Result<Path<String>, PathRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::get(&service, actor, path).await?;
            Ok(answer::<_, $resource>(&item))
        }

        #[doc = $rename_doc]
        #[utoipa::path(
            post,
            path = $renaming,
            operation_id = $rename_id,
            params(
                ("id" = String, Path, description = $the),
                ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
            ),
            request_body = $rename,
            responses(
                (status = 200, description = $now, body = $resource),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
                (status = 404, description = "`not_found`", body = ErrorBody),
                (status = 409, description = "`version_conflict` or `name_taken`", body = ErrorBody),
                (status = 412, description = "`precondition_failed`", body = ErrorBody),
                (status = 413, description = "`payload_too_large`", body = ErrorBody),
                (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
                (status = 422, description = "`invalid_name`", body = ErrorBody),
                (status = 428, description = "`precondition_required`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn rename(
            State(service): State<Arc<$service>>,
            target: Target<<$service as Kinded>::Kind>,
            body: Result<Json<$rename>, JsonRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::rename(&service, target, read(body)?.into()).await?;
            Ok(answer::<_, $resource>(&item))
        }

        #[doc = $icon_doc]
        #[utoipa::path(
            post,
            path = $redrawing,
            operation_id = $icon_id,
            params(
                ("id" = String, Path, description = $the),
                ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
            ),
            request_body = ChangeIconBody,
            responses(
                (status = 200, description = $now, body = $resource),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
                (status = 404, description = "`not_found`", body = ErrorBody),
                (status = 409, description = "`version_conflict`", body = ErrorBody),
                (status = 412, description = "`precondition_failed`", body = ErrorBody),
                (status = 413, description = "`payload_too_large`", body = ErrorBody),
                (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
                (status = 422, description = "`unknown_icon`", body = ErrorBody),
                (status = 428, description = "`precondition_required`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn change_icon(
            State(service): State<Arc<$service>>,
            target: Target<<$service as Kinded>::Kind>,
            body: Result<Json<ChangeIconBody>, JsonRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::change_icon(&service, target, read(body)?).await?;
            Ok(answer::<_, $resource>(&item))
        }

        #[doc = $color_doc]
        #[utoipa::path(
            post,
            path = $tinting,
            operation_id = $color_id,
            params(
                ("id" = String, Path, description = $the),
                ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
            ),
            request_body = ChangeColorBody,
            responses(
                (status = 200, description = $now, body = $resource),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
                (status = 404, description = "`not_found`", body = ErrorBody),
                (status = 409, description = "`version_conflict`", body = ErrorBody),
                (status = 412, description = "`precondition_failed`", body = ErrorBody),
                (status = 413, description = "`payload_too_large`", body = ErrorBody),
                (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
                (status = 422, description = "`unknown_color`", body = ErrorBody),
                (status = 428, description = "`precondition_required`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn change_color(
            State(service): State<Arc<$service>>,
            target: Target<<$service as Kinded>::Kind>,
            body: Result<Json<ChangeColorBody>, JsonRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::change_color(&service, target, read(body)?).await?;
            Ok(answer::<_, $resource>(&item))
        }

        item_handlers!(@state archive, $service, $resource, $archiving, $archive_id,
            $archive_doc, $the, $now, $already);
        item_handlers!(@state unarchive, $service, $resource, $unarchiving, $unarchive_id,
            $unarchive_doc, $the, $now, $not);

        pub(super) fn routes<S>() -> OpenApiRouter<S>
        where
            S: Clone + Send + Sync + 'static,
            Arc<$service>: FromRef<S>,
        {
            OpenApiRouter::new()
                .routes(routes!(list, create))
                .routes(routes!(get))
                .routes(routes!(rename))
                .routes(routes!(archive))
                .routes(routes!(unarchive))
                .routes(routes!(change_icon))
                .routes(routes!(change_color))
        }
    };
    (@state $action:ident, $service:ty, $resource:ident, $path:literal, $id:literal,
        $doc:literal, $the:literal, $now:literal, $code:literal) => {
        #[doc = $doc]
        #[utoipa::path(
            post,
            path = $path,
            operation_id = $id,
            params(
                ("id" = String, Path, description = $the),
                ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
            ),
            request_body = VersionBody,
            responses(
                (status = 200, description = $now, body = $resource),
                (status = 400, description = "`invalid_request`", body = ErrorBody),
                (status = 401, description = "`unauthenticated`", body = ErrorBody),
                (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
                (status = 404, description = "`not_found`", body = ErrorBody),
                (status = 409, description = "`version_conflict`", body = ErrorBody),
                (status = 412, description = "`precondition_failed`", body = ErrorBody),
                (status = 413, description = "`payload_too_large`", body = ErrorBody),
                (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
                (status = 422, description = $code, body = ErrorBody),
                (status = 428, description = "`precondition_required`", body = ErrorBody),
                (status = 503, description = "`unavailable`", body = ErrorBody),
            )
        )]
        async fn $action(
            State(service): State<Arc<$service>>,
            target: Target<<$service as Kinded>::Kind>,
            body: Result<Json<VersionBody>, JsonRejection>,
        ) -> Result<impl IntoResponse, Failure> {
            let item = serve::$action(&service, target, read(body)?.version).await?;
            Ok(answer::<_, $resource>(&item))
        }
    };
}

pub(super) use item_handlers;
