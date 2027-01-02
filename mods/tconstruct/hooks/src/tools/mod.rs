pub mod dig;
pub mod effects;
pub mod felling;
pub mod foods;
pub mod launcher;
pub mod placing;
pub mod tooltip;
pub mod weapons;
pub mod wear;

use ex::parts::PARTS;
use ex::tools::TOOLS;
use mod_api::*;

pub const NAMESPACE: &str = "tconstruct:";

pub fn tool_kind(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    let id = stack.item().id(host);
    let kind = id.strip_prefix(NAMESPACE)?;
    TOOLS
        .iter()
        .any(|tool| tool.id == kind)
        .then(|| kind.to_owned())
}

pub fn register(r: &mut dyn Registrar) {
    foods::register(r);
    launcher::register(r);
    for tool in TOOLS {
        let key = r.item_key(&format!("{NAMESPACE}{}", tool.id));
        r.item_part(key, wear::Wielded);
    }
    for part in PARTS {
        let _ = r.item_key(&format!("{NAMESPACE}{}", part.id));
    }
}
