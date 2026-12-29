use super::*;
use crate::fake::projects;

fn names<'a>(projects: impl IntoIterator<Item = &'a Project>) -> Vec<&'a str> {
    projects.into_iter().map(|p| p.name.as_str()).collect()
}

fn status(uncommitted: usize, unpushed: Option<usize>) -> Status {
    Status { branch: "main".into(), uncommitted, unpushed, behind: unpushed.map(|_| 0), owner: None, repo: None }
}

fn none() -> Filters {
    Filters::default()
}

// The names of the projects that show, in list order.
fn shown(filters: Filters, git: &Statuses) -> Vec<String> {
    let projects = projects();
    let shown = projects.iter().filter(|p| filters.show(p, git, &Inside::new()));
    shown.map(|p| p.name.clone()).collect()
}

fn found(filters: Filters) -> Vec<String> {
    shown(filters, &Statuses::new())
}

#[test]
fn no_filters_show_everything() {
    assert_eq!(found(none()).len(), projects().len());
}

#[test]
fn the_search_needs_every_word_in_any_field() {
    assert_eq!(found(Filters { query: "ROBLOX upgrade".into(), ..none() }), ["Fish Dive"]);
    assert_eq!(found(Filters { query: "spacewar".into(), ..none() }), ["Swamp"]);
}

#[test]
fn every_tag_and_the_status_must_match() {
    let tags = |tags: &[&str]| tags.iter().map(|t| t.to_string()).collect();
    assert_eq!(found(Filters { tags: tags(&["roblox", "game-design"]), ..none() }), ["Roblox Game Loops"]);
    let prototyping = Filters { tags: tags(&["roblox"]), status: "prototyping".into(), ..none() };
    assert_eq!(found(prototyping), ["Fish Dive"]);
}

#[test]
fn kind_owner_stack_and_flags_filter() {
    assert_eq!(found(Filters { group: "Games".into(), ..none() }), ["Swamp", "Fish Dive"]);
    assert_eq!(found(Filters { group: "Archive".into(), ..none() }), ["obby"]);
    assert_eq!(found(Filters { owner: "nari-games".into(), ..none() }), ["Fish Dive"]);
    assert_eq!(found(Filters { stack: "Electron".into(), ..none() }), ["Workstation"]);
    assert_eq!(found(Filters { flagged: true, ..none() }), ["rename"], "an archived folder is never flagged");
    assert_eq!(found(Filters { planned: true, ..none() }), ["Workstation", "Swamp"]);
}

#[test]
fn finished_projects_are_left_out_unless_their_status_is_picked() {
    let unfinished = Filters { unfinished: true, ..none() };
    let left = found(unfinished.clone());
    for name in ["kit-core", "Roblox Game Loops", "obby"] {
        assert!(!left.contains(&name.to_string()), "{name} is released, complete or archived");
    }
    assert_eq!(left.len(), projects().len() - 3);
    assert_eq!(found(Filters { status: "complete".into(), ..unfinished.clone() }), ["Roblox Game Loops"]);
    assert_eq!(Filters { query: "loops".into(), ..unfinished.clone() }.cleared(), unfinished, "the eye stays as it is");
}

#[test]
fn has_changes_keeps_repos_with_work_in_them() {
    let git = Statuses::from([
        ("games/roblox/fish-dive/".into(), status(0, Some(0))),
        ("games/godot/swamp/game/".into(), status(0, Some(3))),
        ("tools/rename/".into(), status(2, None)),
    ]);
    assert_eq!(shown(Filters { changed: true, ..none() }, &git), ["Swamp", "rename"]);
}

#[test]
fn groups_come_by_kind_with_the_archive_last() {
    let (projects, _) = nest(&projects());
    let groups = group(&projects, SortBy::Name, &HashMap::new());
    let labels: Vec<_> = groups.iter().map(|g| g.label).collect();
    assert_eq!(labels, ["Games", "Apps", "Tools", "Frameworks", "Research", "Archive"]);
    assert_eq!(names(groups[0].projects.iter().map(|p| &***p)), ["Fish Dive", "Swamp"]);
}

#[test]
fn the_last_edited_or_largest_come_first_and_those_without_a_number_last_by_name() {
    let kits: Vec<Project> = ["d", "b10", "b2", "a", "C"]
        .map(|name| Project { name: name.into(), path: format!("tools/{name}/"), ..projects()[8].clone() })
        .to_vec();
    let (kits, _) = nest(&kits);
    let order = |sort, by: &[(&str, u64)]| {
        let by = by.iter().map(|(name, at)| (format!("tools/{name}/"), *at)).collect();
        names(group(&kits, sort, &by)[0].projects.iter().map(|p| &***p)).join(" ")
    };
    assert_eq!(order(SortBy::Name, &[]), "a b2 b10 C d", "numbers in order, whatever the case");
    for sort in [SortBy::Edited, SortBy::Size] {
        assert_eq!(order(sort, &[("d", 300), ("a", 100), ("b10", 200)]), "d b10 a b2 C");
        assert_eq!(SortBy::named(sort.name()), sort);
    }
}

#[test]
fn the_most_used_tags_come_first() {
    let counts = tag_counts(&projects());
    assert_eq!(counts[0], ("kit".into(), 3));
    assert_eq!(counts[1].0, "roblox");
}

#[test]
fn a_suites_repos_nest_under_it_and_keep_it_shown_when_one_matches() {
    let (top, inside) = nest(&projects());
    assert!(top.iter().all(|p| p.path != "frameworks/kit/kit-ui/"));
    assert_eq!(names(&inside["frameworks/kit/"]), ["kit-core", "kit-ui"]);
    let filters = Filters { stack: "TypeScript".into(), ..none() };
    let git = Statuses::new();
    assert_eq!(names(top.iter().map(|p| &**p).filter(|p| filters.show(p, &git, &inside))), ["Kit"]);
    assert_eq!(names(top.iter().map(|p| &**p).filter(|p| filters.show(p, &git, &Inside::new()))), Vec::<&str>::new());
}

#[test]
fn a_project_that_isnt_a_repo_sums_the_repos_inside_and_ignores_its_own_entry() {
    let git = Statuses::from([
        ("games/godot/swamp/".into(), status(9, Some(9))),
        ("games/godot/swamp/game/".into(), status(1, Some(2))),
        ("games/godot/swamp/wiki/".into(), status(3, None)),
    ]);
    let all = projects();
    let swamp = all.iter().find(|p| p.name == "Swamp").unwrap();
    let sum = Status { branch: String::new(), ..status(4, Some(2)) };
    assert_eq!(git_of(swamp, &git, &Inside::new()), Some(sum));
    let repo = all.iter().find(|p| p.repo).unwrap();
    assert_eq!(git_of(repo, &Statuses::new(), &Inside::new()), None);
}

#[test]
fn values_in_use_come_once_sorted_without_empty_ones() {
    let projects = projects();
    assert_eq!(values_in_use(projects.iter().flat_map(|p| &p.owner)), ["local", "nari-games", "nyaridev"]);
    assert!(values_in_use(projects.iter().flat_map(|p| &p.stack)).contains(&"Godot 4.7".to_string()));
}

#[test]
fn saved_filters_come_back_and_junk_takes_the_defaults() {
    let saved = json!({
        "query": "old", "tags": ["game", 3], "status": "shipped", "changed": "yes", "sort": "edited", "junk": 1,
    });
    let expected = Filters { tags: vec!["game".into()], status: "shipped".into(), sort: SortBy::Edited, ..none() };
    assert_eq!(Filters::restore(Some(&saved)), expected);
    let kept = Filters { unfinished: true, ..expected };
    assert_eq!(Filters::restore(Some(&kept.save())), kept);
    for junk in [None, Some(&json!("text")), Some(&json!({ "sort": "color" }))] {
        assert_eq!(Filters::restore(junk), none());
    }
}
