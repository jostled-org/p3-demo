//! Attach theme-independent byte ranges to source excerpts before publishing.
use palette_core::{css::css_name, syntect::scope_mapping};
use serde_json::Value;
use std::io::{self, Read};
use syntect::{
    easy::ScopeRangeIterator,
    highlighting::ScopeSelectors,
    parsing::{ParseState, ScopeStack, SyntaxSet},
};
use thiserror::Error;

#[derive(Debug, Error)]
enum Error {
    #[error("Could not read dashboard input: {0}")]
    Input(#[from] io::Error),
    #[error(transparent)]
    Dataset(#[from] p3_dashboard::DatasetError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Invalid source record")]
    Record,
    #[error("Unknown palette scope {0}")]
    Scope(&'static str),
    #[error(transparent)]
    Parse(#[from] syntect::parsing::ParsingError),
    #[error(transparent)]
    Stack(#[from] syntect::parsing::ScopeError),
}

type Mapping = (&'static str, ScopeSelectors);

fn mappings() -> Result<Box<[Mapping]>, Error> {
    scope_mapping()
        .iter()
        .map(|&(name, selectors)| {
            let role = css_name("syntax", name).ok_or(Error::Scope(name))?;
            let selector = selectors
                .join(", ")
                .parse()
                .map_err(|_| Error::Scope(name))?;
            Ok((role, selector))
        })
        .collect()
}

fn role(stack: &ScopeStack, map: &[Mapping]) -> Option<&'static str> {
    map.iter()
        .filter_map(|(name, rule)| Some((rule.does_match(stack.as_slice())?, *name)))
        .max_by(|a, b| a.0.0.total_cmp(&b.0.0))
        .map(|(_, name)| name)
}

fn highlight(site: &mut Value, syntaxes: &SyntaxSet, map: &[Mapping]) -> Result<(), Error> {
    let path = site["path"].as_str().ok_or(Error::Record)?;
    let ext = path.rsplit('.').next().ok_or(Error::Record)?;
    let syntax = syntaxes
        .find_syntax_by_extension(ext)
        .ok_or(Error::Record)?;
    let mut parser = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut lines = Vec::new();
    for line in site["lines"].as_array().ok_or(Error::Record)? {
        let text = line.as_str().ok_or(Error::Record)?;
        let ops = parser.parse_line(text, syntaxes)?;
        let mut tokens = Vec::new();
        for (range, op) in ScopeRangeIterator::new(&ops, text) {
            stack.apply(op)?;
            if range.is_empty() {
                continue;
            }
            tokens.push((range.end, role(&stack, map).unwrap_or("fg")));
        }
        lines.push(tokens);
    }
    site["roles"] = serde_json::to_value(lines)?;
    Ok(())
}

fn main() -> Result<(), Error> {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text)?;
    p3_dashboard::Dataset::parse(&text)?;
    let mut data: Value = serde_json::from_str(&text)?;
    let syntaxes = SyntaxSet::load_defaults_nonewlines();
    let map = mappings()?;
    for site in data["sites"].as_array_mut().ok_or(Error::Record)? {
        highlight(site, &syntaxes, &map)?;
    }
    serde_json::to_writer(io::stdout().lock(), &data)?;
    Ok(())
}
