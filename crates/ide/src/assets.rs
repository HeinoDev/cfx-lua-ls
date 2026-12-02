//! Model and animation names in string arguments of the natives that take them
//! (`RequestModel('prop_x')`, `TaskPlayAnim(ped, 'dict', 'clip', ...)`).
//!
//! Only literal arguments at known positions count. A bare `joaat('x')` is not a
//! model (weapons, components and sounds are hashed the same way); inside a model
//! argument (`CreateObject(joaat('x'), ...)`) it is.

use crate::selection::token_at;
use crate::{Parse, TextRange, TextSize};
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::{SyntaxNode, SyntaxToken};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetRole {
    Model,
    Dict,
    Clip,
}

/// A model, dict or clip name written as a string argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetAt {
    pub role: AssetRole,
    /// As written, between the quotes.
    pub name: String,
    /// Between the quotes (to the end of an unterminated string).
    pub content: TextRange,
    /// For a clip: the dict argument of the same call, when it is a literal.
    pub dict: Option<String>,
}

use AssetRole::{Clip, Dict, Model};

/// Calls and the arguments (0-based) that name a model, dict or clip.
const CALLS: &[(&str, &[(usize, AssetRole)])] = &[
    ("RequestModel", &[(0, Model)]),
    ("HasModelLoaded", &[(0, Model)]),
    ("IsModelValid", &[(0, Model)]),
    ("IsModelInCdimage", &[(0, Model)]),
    ("IsModelAPed", &[(0, Model)]),
    ("IsModelAVehicle", &[(0, Model)]),
    ("SetModelAsNoLongerNeeded", &[(0, Model)]),
    ("CreateObject", &[(0, Model)]),
    ("CreateObjectNoOffset", &[(0, Model)]),
    ("CreateVehicle", &[(0, Model)]),
    ("CreatePed", &[(1, Model)]),
    ("lib.requestModel", &[(0, Model)]),
    ("RequestAnimDict", &[(0, Dict)]),
    ("HasAnimDictLoaded", &[(0, Dict)]),
    ("RemoveAnimDict", &[(0, Dict)]),
    ("DoesAnimDictExist", &[(0, Dict)]),
    ("lib.requestAnimDict", &[(0, Dict)]),
    ("GetAnimDuration", &[(0, Dict), (1, Clip)]),
    ("FindAnimEventPhase", &[(0, Dict), (1, Clip)]),
    ("TaskPlayAnim", &[(1, Dict), (2, Clip)]),
    ("TaskPlayAnimAdvanced", &[(1, Dict), (2, Clip)]),
    ("IsEntityPlayingAnim", &[(1, Dict), (2, Clip)]),
    ("StopAnimTask", &[(1, Dict), (2, Clip)]),
    ("GetEntityAnimCurrentTime", &[(1, Dict), (2, Clip)]),
    ("SetEntityAnimCurrentTime", &[(1, Dict), (2, Clip)]),
    ("GetEntityAnimTotalTime", &[(1, Dict), (2, Clip)]),
    ("PlayEntityAnim", &[(1, Clip), (2, Dict)]),
    ("StopEntityAnim", &[(1, Clip), (2, Dict)]),
    ("TaskSynchronizedScene", &[(2, Dict), (3, Clip)]),
    ("PlaySynchronizedEntityAnim", &[(2, Clip), (3, Dict)]),
];

/// Calls that hash their string: a model when they are a model argument.
const HASHERS: &[&str] = &["joaat", "GetHashKey"];

/// The text of a short string literal and the range between its quotes.
fn string_content(t: &SyntaxToken) -> Option<(TextRange, bool)> {
    let s = t.text();
    let quote = s.chars().next().filter(|q| matches!(q, '\'' | '"'))?;
    let r = t.text_range();
    let closed = s.len() >= 2 && s.ends_with(quote);
    let end = if closed { r.end() - TextSize::from(1) } else { r.end() };
    Some((TextRange::new(r.start() + TextSize::from(1), end), closed))
}

/// The call an argument node belongs to, its callee text and its position.
fn call_of<'a>(arg: &SyntaxNode, text: &'a str) -> Option<(SyntaxNode, &'a str, usize)> {
    let args = arg.parent().filter(|p| p.kind() == ARG_LIST)?;
    let index = args.children().position(|c| &c == arg)?;
    let call = args.parent().filter(|c| c.kind() == CALL_EXPR)?;
    let callee = call.first_child().filter(|c| matches!(c.kind(), NAME_EXPR | INDEX_EXPR))?;
    Some((call, &text[callee.text_range()], index))
}

fn roles(callee: &str) -> Option<&'static [(usize, AssetRole)]> {
    CALLS.iter().find(|(n, _)| *n == callee).map(|(_, r)| *r)
}

/// What the string token `t` names, if it is such an argument.
fn classify(t: &SyntaxToken, text: &str) -> Option<AssetAt> {
    let (content, _) = string_content(t)?;
    let lit = t.parent().filter(|p| p.kind() == LITERAL_EXPR)?;
    let (mut call, mut callee, mut index) = call_of(&lit, text)?;
    let mut hashed = false;
    if HASHERS.contains(&callee) {
        if index != 0 {
            return None;
        }
        (call, callee, index) = call_of(&call, text)?;
        hashed = true;
    }
    let table = roles(callee)?;
    let role = table.iter().find(|(i, _)| *i == index).map(|(_, r)| *r)?;
    if hashed && role != Model {
        return None;
    }
    let dict_literal = || {
        let at = table.iter().find(|(_, r)| *r == Dict).map(|(i, _)| *i)?;
        let args = call.children().find(|c| c.kind() == ARG_LIST)?;
        let arg = args.children().nth(at).filter(|a| a.kind() == LITERAL_EXPR)?;
        let tok = arg.first_token().filter(|t| t.kind() == STRING)?;
        let (r, closed) = string_content(&tok)?;
        closed.then(|| text[r].to_string())
    };
    let dict = if role == Clip { dict_literal() } else { None };
    Some(AssetAt { role, name: text[content].to_string(), content, dict })
}

/// The model, dict or clip name being typed or pointed at.
pub fn asset_at(parse: &Parse, text: &str, offset: TextSize) -> Option<AssetAt> {
    let root = parse.syntax();
    let at = token_at(&root, offset);
    let t = [at.clone().left_biased(), at.right_biased()]
        .into_iter()
        .flatten()
        .find(|t| t.kind() == STRING && t.text_range().start() < offset && offset <= t.text_range().end())?;
    let a = classify(&t, text)?;
    (offset <= a.content.end()).then_some(a)
}

/// Every closed model, dict and clip name a file passes to those natives.
pub fn asset_args(parse: &Parse, text: &str) -> Vec<AssetAt> {
    parse
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| t.kind() == STRING && string_content(t).is_some_and(|(_, closed)| closed))
        .filter_map(|t| classify(&t, text))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(src: &str) -> Vec<(AssetRole, String, Option<String>)> {
        let p = crate::parse(src);
        asset_args(&p, src).into_iter().map(|a| (a.role, a.name, a.dict)).collect()
    }

    #[test]
    fn natives_and_positions() {
        let src = "RequestModel('prop_a')\nCreatePed(4, `x`, 0, 0, 0)\nCreatePed(4, 'a_m_y_x', 0)\nTaskPlayAnim(ped, 'amb@a', 'idle', 8.0)\nPlayEntityAnim(e, 'clip1', 'dict1')\nlib.requestAnimDict('d2')\n";
        assert_eq!(
            all(src),
            vec![
                (Model, "prop_a".into(), None),
                (Model, "a_m_y_x".into(), None),
                (Dict, "amb@a".into(), None),
                (Clip, "idle".into(), Some("amb@a".into())),
                (Clip, "clip1".into(), Some("dict1".into())),
                (Dict, "dict1".into(), None),
                (Dict, "d2".into(), None),
            ]
        );
    }

    #[test]
    fn hashers_only_inside_model_arguments() {
        assert_eq!(all("CreateObject(joaat('prop_b'), 0, 0, 0)"), vec![(Model, "prop_b".into(), None)]);
        assert_eq!(all("CreateObject(GetHashKey('prop_c'), 0)"), vec![(Model, "prop_c".into(), None)]);
        assert!(all("local h = joaat('weapon_pistol')").is_empty());
        assert!(all("TaskPlayAnim(ped, joaat('d'), 'c')").iter().all(|(r, _, _)| *r == Clip));
        assert!(all("GiveWeaponToPed(ped, joaat('weapon_pistol'), 1)").is_empty());
    }

    #[test]
    fn clip_dict_only_when_literal() {
        assert_eq!(all("TaskPlayAnim(ped, dict, 'idle')"), vec![(Clip, "idle".into(), None)]);
        assert!(all("print('prop_a')").is_empty());
    }

    #[test]
    fn at_cursor() {
        let src = "RequestAnimDict('amb@wo')";
        let p = crate::parse(src);
        let a = asset_at(&p, src, TextSize::from(20)).unwrap();
        assert_eq!((a.role, a.name.as_str()), (Dict, "amb@wo"));
        assert!(asset_at(&p, src, TextSize::from(5)).is_none());
        // Unterminated string while typing.
        let src = "TaskPlayAnim(ped, 'amb@wo', 'id";
        let p = crate::parse(src);
        let a = asset_at(&p, src, TextSize::from(src.len() as u32)).unwrap();
        assert_eq!((a.role, a.name.as_str(), a.dict.as_deref()), (Clip, "id", Some("amb@wo")));
    }
}
