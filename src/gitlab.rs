//! Merged MRs from GitLab, through `glab`.

use jiff::Timestamp;
use serde::Deserialize;

use crate::forge::{FileStat, Page, PageInfo, Problem, count, parse, run};
use crate::stats::Mr;

const MINE: &str = "query($after: Time, $before: Time, $cursor: String) { currentUser { \
    mergeRequests: authoredMergeRequests(state: merged, mergedAfter: $after, mergedBefore: $before, first: 50, after: $cursor, sort: MERGED_AT_DESC) ";
const GROUP: &str = "query($group: ID!, $after: Time, $before: Time, $cursor: String) { group(fullPath: $group) { \
    mergeRequests(state: merged, includeSubgroups: true, mergedAfter: $after, mergedBefore: $before, first: 50, after: $cursor, sort: MERGED_AT_DESC) ";
const FIELDS: &str = "{ pageInfo { hasNextPage endCursor } \
    nodes { iid mergedAt sourceBranch targetBranch project { id fullPath } diffStats { path additions deletions } } } } }";

/// `glab`'s default server, which `GITLAB_HOST` overrides.
pub fn host() -> Result<String, Problem> {
    let out = run("glab", &["config", "get", "host"])?;
    let host = String::from_utf8_lossy(&out).trim().to_string();
    Ok(if host.is_empty() {
        "gitlab.com".into()
    } else {
        host
    })
}

pub fn fetch_page(
    host: &str,
    group: Option<&str>,
    after: Timestamp,
    before: Timestamp,
    cursor: Option<&str>,
    sweet_city: bool,
) -> Result<Page, Problem> {
    let start = if group.is_some() { GROUP } else { MINE };
    let mut query = format!("query={start}{FIELDS}");
    if sweet_city {
        query = query.replace("iid mergedAt", "iid mergedAt author { username }");
    }
    let variable = group.map(|g| format!("group={g}"));
    let (after, before) = (format!("after={after}"), format!("before={before}"));
    let cursor = cursor.map(|c| format!("cursor={c}"));
    let mut args = vec!["api", "graphql", "--hostname", host];
    args.extend(["-f", &query, "-f", &after, "-f", &before]);
    for variable in [&variable, &cursor].into_iter().flatten() {
        args.extend(["-f", variable]);
    }
    parse_page(&run("glab", &args)?, group)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    current_user: Option<Merges>,
    group: Option<Merges>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Merges {
    merge_requests: Connection,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection {
    page_info: PageInfo,
    nodes: Vec<Node>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Author {
    username: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Node {
    author: Option<Author>,
    iid: String,
    merged_at: Option<Timestamp>,
    source_branch: String,
    target_branch: String,
    project: Project,
    diff_stats: Option<Vec<FileStat>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    id: String,
    full_path: String,
}

fn parse_page(body: &[u8], group: Option<&str>) -> Result<Page, Problem> {
    let data = parse::<Data>(body).map_err(|e| format!("GitLab: {e}"))?;
    let merges = match group {
        None => data
            .and_then(|d| d.current_user)
            .ok_or(Problem::LoggedOut)?,
        Some(group) => data
            .and_then(|d| d.group)
            .ok_or_else(|| format!("GitLab shows you no group \"{group}\""))?,
    };
    let Connection { page_info, nodes } = merges.merge_requests;
    Ok(Page {
        mrs: nodes.into_iter().filter_map(to_mr).collect(),
        next: page_info.next(),
    })
}

fn to_mr(node: Node) -> Option<Mr> {
    let files = node.diff_stats.unwrap_or_default();
    let (added, deleted) = count(&node.source_branch, &node.target_branch, &files);
    Some(Mr {
        author: node.author.map(|a| a.username),
        repo_id: node.project.id,
        repo: node.project.full_path,
        iid: node.iid.parse().ok()?,
        merged_at: node.merged_at?.as_second(),
        added,
        deleted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_page() {
        let body = br#"{"data":{"currentUser":{"mergeRequests":{"pageInfo":{"hasNextPage":true,"endCursor":"abc"},"nodes":[
            {"iid":"7","mergedAt":"2026-12-22T07:50:22Z","sourceBranch":"feat/x","targetBranch":"main",
            "project":{"id":"gid://gitlab/Project/3","fullPath":"town/hall"},"diffStats":[{"path":"src/a.rs","additions":10,"deletions":4},{"path":"Cargo.lock","additions":900,"deletions":800}]}]}}}}"#;
        let page = parse_page(body, None).unwrap();
        assert_eq!(page.next.as_deref(), Some("abc"));
        assert_eq!(page.mrs[0].name(), "hall#7");
        assert_eq!(page.mrs[0].repo_id, "gid://gitlab/Project/3");
        assert_eq!((page.mrs[0].added, page.mrs[0].deleted), (10, 4));
    }

    #[test]
    fn a_missing_login_is_reported() {
        let error = parse_page(br#"{"data":{"currentUser":null}}"#, None).unwrap_err();
        assert_eq!(error, Problem::LoggedOut);
        let error = parse_page(br#"{"data":{"group":null}}"#, Some("mill")).unwrap_err();
        assert_eq!(
            error,
            Problem::Other("GitLab shows you no group \"mill\"".into())
        );
    }
}
