//! The views module contains the components for all Layouts and Routes for our app. Each layout and route in our [`Route`]
//! enum will render one of these components.
//!
//!
//! The [`Home`] and [`Blog`] components will be rendered when the current route is [`Route::Home`] or [`Route::Blog`] respectively.
//!
//!
//! The [`Navbar`] component will be rendered on all pages of our app since every page is under the layout. The layout defines
//! a common wrapper around all child routes.

mod home;
pub use home::Home;

mod main;
pub use main::Main;

mod projects;
pub use projects::{Projects, ProjectsSection};

mod experience;
pub use experience::{Experience, ExperienceSection};

mod tils;
pub use tils::{TilDetail, Tils, TilsSection};

mod learn;
pub use learn::{Learn, LearnArticle, LearnSeries};

pub mod admin;
pub use admin::{
    AdminLayout, AdminLearn, AdminLearnEdit, AdminLearnNew, AdminLogin,
};
