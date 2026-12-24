use dioxus::prelude::*;
use crate::views::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AdminLayout)]
        #[route("/admin-login")]
        AdminLogin {},
        #[route("/admin-learn")]
        AdminLearn {},
        #[route("/admin-learn-new")]
        AdminLearnNew {},
        #[route("/admin-learn-edit?:id")]
        AdminLearnEdit { id: String },
    #[end_layout]

    #[layout(Main)]
        #[route("/")]
        Home {},
        #[route("/projects")]
        Projects {},
        #[route("/tils/:id")]
        TilDetail { id: String },
        #[route("/experience")]
        Experience {},
        #[route("/tils")]
        Tils {},
        #[route("/learn")]
        Learn {},
        #[route("/learn/:series_slug")]
        LearnSeries { series_slug: String },
        #[route("/learn/:series_slug/:article_slug")]
        LearnArticle { series_slug: String, article_slug: String },
}
