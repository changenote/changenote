//! Best-effort attribution. Only a complete search can establish a unique PR.
use super::changenote;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BATCH: usize = 10;
const MAX_REQUESTS: usize = 64;
const MAX_PAGES: usize = 20;
const PAGE_INFO: &str = "pageInfo { hasNextPage endCursor }";
const AUTHORS: &str = "nodes { user { login } } pageInfo { hasNextPage endCursor }";

pub(super) fn resolve(
    repository: &str,
    base: Option<&str>,
    commits: &BTreeSet<String>,
) -> BTreeMap<String, changenote::PullRequest> {
    if commits.is_empty() {
        return BTreeMap::new();
    }
    let authenticated = ["GH_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()));
    if !authenticated {
        eprintln!("warning: GitHub attribution needs GH_TOKEN or GITHUB_TOKEN");
        return BTreeMap::new();
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    resolve_with(repository, base, commits, |request| {
        let timeout = deadline.checked_duration_since(Instant::now())?;
        let mut command = Command::new("gh");
        command
            .args(["api", "graphql", "--hostname", "github.com", "--input", "-"])
            .env("GH_HOST", "github.com")
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .stderr(Stdio::null());
        let input = serde_json::to_vec(&request).ok()?;
        if input.len() > 128 * 1024 {
            return None;
        }
        let (status, output) = super::process::capture(
            &mut command,
            input,
            timeout.min(Duration::from_secs(10)),
            2 * 1024 * 1024,
        )
        .ok()?;
        // gh exits nonzero even for GraphQL errors scoped to one alias.
        let response: Value = serde_json::from_slice(&output).ok()?;
        (status.success() || response["errors"].is_array()).then_some(response)
    })
}

fn resolve_with(
    repository: &str,
    base: Option<&str>,
    commits: &BTreeSet<String>,
    send: impl FnMut(Value) -> Option<Value>,
) -> BTreeMap<String, changenote::PullRequest> {
    // Core validates the canonical repository URL before requesting attribution.
    let Some((owner, name)) = repository
        .strip_prefix("https://github.com/")
        .and_then(|s| s.split_once('/'))
    else {
        return BTreeMap::new();
    };
    let mut client = Client {
        owner,
        name,
        base: base.map(str::to_owned),
        send,
        remaining: MAX_REQUESTS,
        incomplete: false,
    };
    let sources = client.sources(commits);
    let authors = client.contributors(sources.values().map(|&number| (number, None)).collect());
    if client.incomplete {
        eprintln!(
            "warning: GitHub attribution is incomplete; some lookups failed or exceeded a limit"
        );
    }
    sources
        .into_iter()
        .map(|(sha, number)| {
            let authors = authors.get(&number).cloned().unwrap_or_default();
            (sha, changenote::PullRequest { number, authors })
        })
        .collect()
}

struct Page<'a> {
    nodes: &'a [Value],
    next: Option<String>,
}

fn page(connection: &Value) -> Option<Page<'_>> {
    let info = &connection["pageInfo"];
    let next = if info["hasNextPage"].as_bool()? {
        let cursor = info["endCursor"].as_str()?;
        if cursor.is_empty() || cursor.len() > 1024 {
            return None;
        }
        Some(cursor.to_owned())
    } else {
        None
    };
    Some(Page {
        nodes: connection["nodes"].as_array()?,
        next,
    })
}

struct Client<'a, F> {
    owner: &'a str,
    name: &'a str,
    base: Option<String>,
    send: F,
    remaining: usize,
    incomplete: bool,
}

impl<F: FnMut(Value) -> Option<Value>> Client<'_, F> {
    fn query(&mut self, fields: &str) -> Option<Value> {
        let branch = if self.base.is_none() {
            "defaultBranchRef { name }"
        } else {
            ""
        };
        let query = format!(
            "query($owner: String!, $name: String!) {{ repository(owner: $owner, name: $name) {{ {branch} {fields} }} }}"
        );
        let mut response = (self.send)(json!({
            "query": query, "variables": {"owner": self.owner, "name": self.name}
        }))?;
        if response.get("errors").is_some() {
            self.incomplete = true;
        }
        let repo = response.get_mut("data")?.get_mut("repository")?;
        if self.base.is_none() {
            self.base = Some(repo["defaultBranchRef"]["name"].as_str()?.to_owned());
        }
        Some(repo.take())
    }

    // A failed alias must not discard other sources or already confirmed authors.
    fn pages<K: Ord + Clone>(
        &mut self,
        mut pending: BTreeMap<K, Option<String>>,
        prefix: char,
        connection: &str,
        field: impl Fn(&K, &Value) -> String,
        mut visit: impl FnMut(&K, &Page<'_>, &str) -> Option<()>,
    ) {
        for _ in 0..MAX_PAGES {
            let requests: Vec<_> = std::mem::take(&mut pending).into_iter().collect();
            if requests.is_empty() {
                return;
            }
            for batch in requests.chunks(BATCH) {
                if self.remaining == 0 {
                    self.incomplete = true;
                    return;
                }
                self.remaining -= 1;
                let mut fields = String::new();
                for (i, (key, cursor)) in batch.iter().enumerate() {
                    fields.push_str(&format!("{prefix}{i}: {} ", field(key, &json!(cursor))));
                }
                let Some(repo) = self.query(&fields) else {
                    self.incomplete = true;
                    continue;
                };
                for (i, (key, cursor)) in batch.iter().enumerate() {
                    let Some(result) = page(&repo[format!("{prefix}{i}")][connection]) else {
                        self.incomplete = true;
                        continue;
                    };
                    if visit(key, &result, self.base.as_deref().unwrap()).is_none()
                        || (result.next.is_some() && result.next == *cursor)
                    {
                        self.incomplete = true;
                    } else if result.next.is_some() {
                        pending.insert(key.clone(), result.next);
                    }
                }
            }
        }
        self.incomplete |= !pending.is_empty();
    }

    fn sources(&mut self, commits: &BTreeSet<String>) -> BTreeMap<String, u64> {
        let repository = format!("{}/{}", self.owner, self.name);
        let mut candidates = BTreeMap::<_, BTreeSet<u64>>::new();
        let mut sources = BTreeMap::new();
        self.pages(
            commits.iter().map(|sha| (sha, None)).collect(),
            'c',
            "associatedPullRequests",
            |sha, cursor| format!(
                "object(oid: {}) {{ ... on Commit {{ associatedPullRequests(first: 50, after: {cursor}) {{
                    nodes {{ number merged baseRefName repository {{ nameWithOwner }} }} {PAGE_INFO}
                }} }} }}", json!(sha)),
            |sha, page, base| {
                let matches = candidates.entry(*sha).or_default();
                for pr in page.nodes {
                    if pr["merged"].as_bool()?
                        && pr["baseRefName"].as_str()? == base
                        && pr["repository"]["nameWithOwner"].as_str()?.eq_ignore_ascii_case(&repository)
                    {
                        matches.insert(pr["number"].as_u64().filter(|n| *n > 0)?);
                    }
                }
                if page.next.is_none() && matches.len() == 1 {
                    sources.insert((*sha).clone(), *matches.first()?);
                }
                Some(())
            },
        );
        sources
    }

    fn contributors(
        &mut self,
        numbers: BTreeMap<u64, Option<String>>,
    ) -> BTreeMap<u64, Vec<String>> {
        // Different PRs can share commits. Fetch additional author pages once per OID.
        let mut pulls = BTreeMap::<_, BTreeSet<String>>::new();
        let mut authors = BTreeMap::new();
        let mut more = BTreeMap::new();
        let mut missing = false;
        self.pages(
            numbers,
            'p',
            "commits",
            |number, cursor| format!(
                "pullRequest(number: {number}) {{ commits(first: 50, after: {cursor}) {{
                    nodes {{ commit {{ oid parents(first: 1) {{ totalCount }} authors(first: 20) {{ {AUTHORS} }} }} }}
                    {PAGE_INFO}
                }} }}"),
            |number, commits, _| {
                for node in commits.nodes {
                    let commit = &node["commit"];
                    let Some(parents) = commit["parents"]["totalCount"].as_u64() else {
                        missing = true;
                        continue;
                    };
                    if parents > 1 {
                        continue;
                    }
                    let oid = commit["oid"].as_str().filter(|s| !s.is_empty() && s.len() <= 64);
                    let (Some(oid), Some(page)) = (oid, page(&commit["authors"])) else {
                        missing = true;
                        continue;
                    };
                    pulls.entry(*number).or_default().insert(oid.to_owned());
                    collect_authors(authors.entry(oid.to_owned()).or_default(), page.nodes);
                    if page.next.is_some() {
                        more.insert(oid.to_owned(), page.next);
                    }
                }
                Some(())
            },
        );
        self.pages(
            more,
            'a',
            "authors",
            |oid, cursor| format!(
                "object(oid: {}) {{ ... on Commit {{ authors(first: 100, after: {cursor}) {{ {AUTHORS} }} }} }}", json!(oid)),
            |oid, page, _| {
                collect_authors(authors.get_mut(oid)?, page.nodes);
                Some(())
            },
        );
        self.incomplete |= missing;
        pulls
            .into_iter()
            .map(|(number, oids)| {
                let logins: BTreeSet<_> = oids.iter().flat_map(|oid| &authors[oid]).collect();
                (number, logins.into_iter().cloned().collect())
            })
            .collect()
    }
}

fn collect_authors(logins: &mut BTreeSet<String>, nodes: &[Value]) {
    for actor in nodes {
        if let Some(login) = actor["user"]["login"].as_str() {
            // Exclude brackets, including the [bot] suffix, from Markdown links.
            let key = login.to_ascii_lowercase();
            if !matches!(key.as_str(), "copilot" | "claude")
                && !key.is_empty()
                && key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
            {
                logins.insert(key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "https://github.com/owner/repo";

    fn connection(nodes: Vec<Value>, next: Option<&str>) -> Value {
        json!({"nodes": nodes, "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next}})
    }

    fn pr(number: u64) -> Value {
        json!({"number":number, "merged":true, "baseRefName":"stable",
            "repository":{"nameWithOwner":"Owner/Repo"}})
    }

    fn source(nodes: Vec<Value>, next: Option<&str>) -> Value {
        json!({"associatedPullRequests": connection(nodes, next)})
    }

    fn actor(login: &str) -> Value {
        json!({"user":{"login":login}})
    }

    fn commit(oid: &str, parents: u8, authors: Vec<Value>, next: Option<&str>) -> Value {
        json!({"commit": {"oid": oid, "parents":{"totalCount": parents},
            "authors":connection(authors, next)}})
    }

    #[test]
    fn requires_one_merged_pull_on_the_default_branch_in_the_same_repo() {
        let mut fork = pr(2);
        fork["repository"]["nameWithOwner"] = json!("fork/repo");
        let mut open = pr(3);
        open["merged"] = json!(false);
        let mut main = pr(4);
        main["baseRefName"] = json!("main");
        let mut calls = 0;
        let commits = ["a".repeat(40), "b".repeat(40), "c".repeat(40)].into();
        let results = resolve_with(REPO, None, &commits, |request| {
            calls += 1;
            assert_eq!(
                request["variables"],
                json!({"owner":"owner", "name":"repo"})
            );
            let query = request["query"].as_str().unwrap();
            let repo = match calls {
                1 => {
                    assert!(query.contains("defaultBranchRef"));
                    for sha in &commits {
                        assert_eq!(query.matches(sha).count(), 1);
                    }
                    json!({"defaultBranchRef":{"name":"stable"},
                        "c0":source(vec![fork.clone(),open.clone(),main.clone(),pr(1)],None),
                        "c1":source(vec![pr(1)],Some("next")),
                        "c2":source(vec![pr(1)],Some("more"))})
                }
                2 => {
                    assert!(!query.contains("defaultBranchRef"));
                    assert!(query.contains("after: \"next\""));
                    assert!(query.contains("after: \"more\""));
                    json!({"c0":source(vec![pr(1)],None),"c1":source(vec![pr(2)],None)})
                }
                3 => {
                    assert_eq!(query.matches("pullRequest(").count(), 1);
                    assert!(query.contains("pullRequest(number: 1)"));
                    json!({"p0":{"commits":connection(vec![],None)}})
                }
                _ => unreachable!(),
            };
            Some(json!({"data":{"repository":repo}}))
        });
        assert_eq!(calls, 3);
        assert_eq!(results.len(), 2);
        for sha in ["a".repeat(40), "b".repeat(40)] {
            assert_eq!(results[&sha].number, 1);
            assert!(results[&sha].authors.is_empty());
        }
    }

    #[test]
    fn paginates_commits_and_shared_coauthors_but_not_merges() {
        let mut calls = 0;
        let commits = ["a".repeat(40), "b".repeat(40)].into();
        let results = resolve_with(REPO, Some("stable"), &commits, |request| {
            calls += 1;
            let query = request["query"].as_str().unwrap();
            assert!(!query.contains("defaultBranchRef"));
            let repo = match calls {
                1 => json!({"c0":source(vec![pr(7)],None),"c1":source(vec![pr(8)],None)}),
                2 => {
                    assert_eq!(query.matches("pullRequest(").count(), 2);
                    let shared = commit(
                        "abc",
                        1,
                        vec![
                            actor("Zoe"),
                            actor("ci[bot]"),
                            actor("Copilot"),
                            actor("CLAUDE"),
                            json!({"user":null,"name":"NotALogin"}),
                        ],
                        Some("authors"),
                    );
                    let merge = commit("def", 2, vec![actor("merger")], Some("ignored"));
                    json!({"p0":{"commits":connection(vec![shared.clone(),merge],Some("commits"))},
                           "p1":{"commits":connection(vec![shared],None)}})
                }
                3 => {
                    assert!(query.contains("after: \"commits\""));
                    assert_eq!(query.matches("pullRequest(").count(), 1);
                    let root = commit("ghi", 0, vec![actor("bob"), actor("zoe")], None);
                    json!({"p0":{"commits":connection(vec![root],None)}})
                }
                4 => {
                    assert_eq!(query.matches("object(").count(), 1);
                    assert!(query.contains("after: \"authors\""));
                    assert!(query.contains("oid: \"abc\""));
                    json!({"a0":{"authors":connection(vec![actor("alice")],None)}})
                }
                _ => unreachable!(),
            };
            Some(json!({"data":{"repository":repo}}))
        });
        assert_eq!(calls, 4);
        assert_eq!(results[&"a".repeat(40)].authors, ["alice", "bob", "zoe"]);
        assert_eq!(results[&"b".repeat(40)].authors, ["alice", "zoe"]);
    }

    #[test]
    fn failures_preserve_confirmed_prs_and_authors_but_not_unfinished_searches() {
        let mut calls = 0;
        let commits = (0..5).map(|n| format!("{n:040x}")).collect();
        let results = resolve_with(REPO, Some("stable"), &commits, |_| {
            calls += 1;
            match calls {
                1 => Some(
                    json!({"errors":[{"path":["repository","c2"]}], "data":{"repository":{
                        "c0":source(vec![pr(1)],None), "c1":source(vec![pr(2)],None), "c2":null,
                        "c3":source(vec![pr(3)],Some("next")), "c4":source(vec![pr(4),Value::Null],None)
                    }}}),
                ),
                2 | 4 => None,
                3 => {
                    let known = commit("abc", 1, vec![actor("alice")], None);
                    Some(json!({"data":{"repository":{"p0":null,
                        "p1":{"commits":connection(vec![Value::Null,known],Some("more"))}}}}))
                }
                _ => unreachable!(),
            }
        });
        assert_eq!(calls, 4);
        assert_eq!(results.len(), 2);
        assert!(results[&format!("{:040x}", 0)].authors.is_empty());
        assert_eq!(results[&format!("{:040x}", 1)].authors, ["alice"]);
    }

    #[test]
    fn malformed_or_incomplete_searches_never_establish_uniqueness() {
        let commits = ["a".repeat(40)].into();
        for response in [
            Value::Null,
            json!([]),
            json!({"data":{"repository":{"c0":source(vec![pr(1)],None)}}}),
        ] {
            assert!(resolve_with(REPO, None, &commits, |_| Some(response.clone())).is_empty());
        }
        for limit in [2, MAX_PAGES] {
            let mut calls = 0;
            let results = resolve_with(REPO, Some("stable"), &commits, |_| {
                calls += 1;
                let cursor = if limit == 2 {
                    "same".to_owned()
                } else {
                    calls.to_string()
                };
                Some(json!({"data":{"repository":{"c0":source(vec![pr(1)],Some(&cursor))}}}))
            });
            assert!(results.is_empty());
            assert_eq!(calls, limit);
        }
    }

    #[test]
    fn bounds_batch_size_and_total_requests_even_on_failure() {
        let commits = (0..=BATCH * MAX_REQUESTS)
            .map(|n| format!("{n:040x}"))
            .collect();
        let mut calls = 0;
        let results = resolve_with(REPO, Some("stable"), &commits, |request| {
            calls += 1;
            assert_eq!(
                request["query"]
                    .as_str()
                    .unwrap()
                    .matches("object(")
                    .count(),
                BATCH
            );
            None
        });
        assert_eq!(calls, MAX_REQUESTS);
        assert!(results.is_empty());
    }
}
