use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::TurkiyeConfig;

/// Registers the `turkiye` config section and, with the `database` feature, the package's migrations (`provinces`,
/// `districts`, `neighbourhoods`, `ptt_imports`) and the `turkiye:seed` and `turkiye:install` commands.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_turkiye::TurkiyeServiceProvider);
/// })
/// ```
///
/// Then run `laravel migrate`, `laravel turkiye:seed` and (optionally) `laravel turkiye:install`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TurkiyeServiceProvider;

::laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for TurkiyeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        // The commands receive the settings through the container.
        app.singleton(async |app| Ok(app.config().section::<TurkiyeConfig>().clone()));

        #[cfg(feature = "database")]
        app.migrations().add(migrations());

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
