//! Help → project links (the source repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// This app's source repository.
pub const GITHUB_URL: &str = "https://github.com/medomohamed22/Illustrator_ai";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.github", "Rasmly on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(GITHUB_URL.into())),
        cmd!(query "help.links", "Links", [], None, "{} → {github}", always, |_, _| {
            Ok(json!({ "github": GITHUB_URL }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/medomohamed22/Illustrator_ai");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["github"], "https://github.com/medomohamed22/Illustrator_ai");
    }
}
