// proa:document-root
use std::future::Future;

use proa::{html, raw_text_ok, DataLoader, RenderOutcome, WebContext, WebRender, WriteError};

pub struct RootDocument<C> {
    pub title: &'static str,
    pub content: C,
}

impl<L, C> WebRender<L> for RootDocument<C>
where
    L: DataLoader,
    C: WebRender<L> + Send + 'static,
{
    fn render(
        self,
        cx: &mut WebContext<L>,
    ) -> RenderOutcome<impl Future<Output = Result<(), WriteError>>> {
        RenderOutcome::pending(async move {
            let RootDocument { title, content } = self;
            let (stylesheet, visual_script, script) = if cx.request().has_public_assets() {
                (
                    "public/styles.css",
                    "public/visual_editors.js",
                    "public/playground.js",
                )
            } else {
                (
                    "/static/styles.css",
                    "/static/visual_editors.js",
                    "/static/playground.js",
                )
            };
            let stylesheet = cx.url(stylesheet);
            let visual_script = cx.url(visual_script);
            let script = cx.url(script);
            html! {
                <!DOCTYPE html>
                <html lang="id" data-theme="light">
                    <head>
                        <meta charset="utf-8" />
                        <meta name="viewport" content="width=device-width, initial-scale=1" />
                        <title>{raw_text_ok(title)}</title>
                        <link rel="stylesheet" href={stylesheet} />
                        <script defer src={visual_script}></script>
                        <script defer src={script}></script>
                    </head>
                    <body>{content}</body>
                </html>
            }
            .render(cx)
            .resolve()
            .await
        })
    }
}
