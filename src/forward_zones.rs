//! Forward zones: names in a configured zone go to that zone's own resolvers.
//!
//! Each `[[forward_zones]]` entry adds a `ForwardZoneHandler` for its zone to
//! the catalog, which picks the most specific zone holding the queried name;
//! everything else reaches the root handler (the upstreams, or recursion) as
//! before. A name that matches one of its zone's `exclude` lines skips the
//! zone handlers and goes to a second catalog holding only that same root
//! handler. Filtering happens in front of both, so a blocked name in a forward
//! zone is still blocked.

use std::sync::Arc;

use hickory_server::{
    proto::rr::{LowerName, Name},
    zone_handler::Catalog,
};

use crate::{
    config::Config,
    forwarder::{ForwarderError, forward_handler},
    rules::Matcher,
};

/// One zone's name and the names in it that are not forwarded.
struct Route {
    zone: String,
    exclude: Vec<Matcher>,
}

/// The configured forward zones, as far as `FilterHandler` needs them.
pub struct ForwardZones {
    /// Most specific zone first.
    routes: Vec<Route>,
    /// The root handler alone, for excluded names.
    default: Catalog,
}

impl ForwardZones {
    /// Add a handler per configured zone to `catalog`, which must already
    /// hold the root handler. Returns `None` when no zone is configured.
    pub fn install(catalog: &mut Catalog, config: &Config) -> Result<Option<Self>, ForwarderError> {
        if config.forward_zones.is_empty() {
            return Ok(None);
        }
        let root = LowerName::new(&Name::root());
        let mut default = Catalog::new();
        if let Some(handlers) = catalog.find(&root) {
            default.upsert(root, handlers.clone());
        }
        let mut routes = Vec::new();
        for zone in &config.forward_zones {
            let name = zone.name();
            let origin = Name::from_ascii(format!("{name}."))
                .map_err(|e| ForwarderError::new(format!("zone `{name}`: {e}")))?;
            let handler = forward_handler(origin.clone(), &zone.upstreams, config.cache_size)?;
            catalog.upsert(LowerName::new(&origin), vec![Arc::new(handler)]);
            routes.push(Route {
                zone: name,
                exclude: zone.exclusions(),
            });
        }
        routes.sort_by_key(|route| std::cmp::Reverse(route.zone.len()));
        Ok(Some(Self { routes, default }))
    }

    /// The catalog for excluded names, when `qname` is one.
    pub fn bypass(&self, qname: &str) -> Option<&Catalog> {
        let name = qname
            .strip_suffix('.')
            .unwrap_or(qname)
            .to_ascii_lowercase();
        let route = self
            .routes
            .iter()
            .find(|route| in_zone(&name, &route.zone))?;
        route
            .exclude
            .iter()
            .any(|matcher| matcher.matches(&name))
            .then_some(&self.default)
    }
}

/// Whether `name` is `zone` or below it (both normalised).
fn in_zone(name: &str, zone: &str) -> bool {
    name == zone
        || name
            .strip_suffix(zone)
            .is_some_and(|rest| rest.ends_with('.'))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::forwarder::build_catalog;

    fn zones(tables: &str) -> ForwardZones {
        let config = Config::parse(
            Path::new("test.toml"),
            &format!("upstreams = [\"192.0.2.53\"]\n{tables}"),
        )
        .expect("config");
        let mut catalog = build_catalog(&config).expect("catalog");
        ForwardZones::install(&mut catalog, &config)
            .expect("install")
            .expect("zones")
    }

    #[tokio::test]
    async fn only_excluded_names_in_their_zone_bypass_it() {
        let zones = zones(
            "[[forward_zones]]\nzone = \"home.example\"\nupstreams = [\"192.0.2.1\"]\n\
             exclude = [\"regex ^_acme-challenge\\\\.\", \"domain public.home.example\"]\n\
             [[forward_zones]]\nzone = \"lab.home.example\"\nupstreams = [\"192.0.2.2\"]\n",
        );
        for excluded in [
            "_acme-challenge.nas.home.example.",
            "_ACME-challenge.home.example",
            "public.home.example.",
        ] {
            assert!(zones.bypass(excluded).is_some(), "{excluded}");
        }
        for forwarded in [
            "nas.home.example.",
            "home.example.",
            "x_acme-challenge.home.example.",
            // The most specific zone decides, and it excludes nothing.
            "_acme-challenge.lab.home.example.",
            // Not in any zone, so not affected at all.
            "_acme-challenge.other.example.",
            "nothome.example.",
        ] {
            assert!(zones.bypass(forwarded).is_none(), "{forwarded}");
        }
    }

    #[tokio::test]
    async fn no_zones_installs_nothing() {
        let config =
            Config::parse(Path::new("test.toml"), "upstreams = [\"192.0.2.53\"]").expect("config");
        let mut catalog = build_catalog(&config).expect("catalog");
        assert!(
            ForwardZones::install(&mut catalog, &config)
                .expect("install")
                .is_none()
        );
    }
}
