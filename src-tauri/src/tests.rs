use crate::git::{cherry_pick, diff, locks, merge_rebase, repo};
use crate::models::{CherryPickBatchRequest, CherryPickItemRequest};
use git2::{Repository, Signature};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn init_test_repo() -> (TempDir, Repository) {
    let dir = TempDir::new().unwrap();
    let r = Repository::init(dir.path()).unwrap();
    let mut cfg = r.config().unwrap();
    cfg.set_str("user.name", "Mach Tester").unwrap();
    cfg.set_str("user.email", "tester@gitmach.dev").unwrap();
    (dir, r)
}

fn commit_file(repo: &Repository, rel: &str, content: &str, msg: &str) -> git2::Oid {
    let workdir = repo.workdir().unwrap();
    let full = workdir.join(rel);
    if let Some(p) = full.parent() {
        fs::create_dir_all(p).unwrap();
    }
    fs::write(&full, content).unwrap();

    let mut index = repo.index().unwrap();
    index.add_path(Path::new(rel)).unwrap();
    index.write().unwrap();
    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = Signature::now("Mach Tester", "tester@gitmach.dev").unwrap();

    let parents: Vec<git2::Commit> = match repo.head() {
        Ok(h) => vec![h.peel_to_commit().unwrap()],
        Err(_) => vec![],
    };
    let parent_refs: Vec<&git2::Commit> = parents.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, msg, &tree, &parent_refs)
        .unwrap()
}

#[test]
fn test_workspace_status_and_large_file_intercept() {
    let (dir, r) = init_test_repo();
    commit_file(&r, "README.md", "# GitMach\n", "init");

    let repo_path = dir.path().to_string_lossy().to_string();
    fs::write(dir.path().join("README.md"), "# GitMach v2\n").unwrap();
    fs::write(dir.path().join("big.log"), "A".repeat(2048)).unwrap();

    let ws = repo::get_workspace_status(&repo_path, 1024).unwrap();
    assert_eq!(ws.unstaged.len(), 1);
    assert_eq!(ws.untracked.len(), 1);
    assert!(ws.untracked[0].is_large_file);

    let big_diff = diff::get_file_diff(&repo_path, "big.log", false, 1024, false).unwrap();
    assert!(big_diff.is_large_file);
    assert!(big_diff.hunks.is_empty());

    let chunk = diff::read_large_file_chunk(
        &dir.path().join("big.log").to_string_lossy(),
        0,
        512,
    )
    .unwrap();
    assert_eq!(chunk.content.len(), 512);
    assert_eq!(chunk.next_offset, Some(512));
    assert_eq!(chunk.total_size, 2048);
}

#[test]
fn test_binary_file_locks() {
    let (dir, _r) = init_test_repo();
    let repo_path = dir.path().to_string_lossy().to_string();

    let entry = locks::lock_file(&repo_path, "assets\\hero.png", None, Some("美术锁定".into())).unwrap();
    assert_eq!(entry.path, "assets/hero.png");
    let list = locks::list_file_locks(&repo_path).unwrap();
    assert_eq!(list.len(), 1);

    locks::unlock_file(&repo_path, "assets/hero.png").unwrap();
    let list_after = locks::list_file_locks(&repo_path).unwrap();
    assert!(list_after.is_empty());
}

#[test]
fn test_conflict_marker_parser() {
    let sample = "line1\n<<<<<<< HEAD\nours line\n=======\ntheirs line\n>>>>>>> feat\nline2\n";
    let hunks = merge_rebase::parse_conflict_markers(sample);
    assert_eq!(hunks.len(), 1);
    assert_eq!(hunks[0].ours_label, "HEAD");
    assert_eq!(hunks[0].theirs_label, "feat");
    assert_eq!(hunks[0].ours_content, "ours line");
    assert_eq!(hunks[0].theirs_content, "theirs line");
}

#[tokio::test]
async fn test_batch_cherry_pick_topo_sort_and_rollback() {
    let (dir, r) = init_test_repo();
    let repo_path = dir.path().to_string_lossy().to_string();

    let base_oid = commit_file(&r, "app.txt", "base\n", "base commit");
    let base_commit = r.find_commit(base_oid).unwrap();

    // 创建 feature 分支并提交 3 条连续提交
    r.branch("feature", &base_commit, false).unwrap();
    r.set_head("refs/heads/feature").unwrap();
    let c1 = commit_file(&r, "f1.txt", "one\n", "feat: one");
    let c2 = commit_file(&r, "f2.txt", "two\n", "feat: two");
    let c3 = commit_file(&r, "f3.txt", "three\n", "feat: three");

    // 切回默认分支
    let default_ref = if r.find_branch("master", git2::BranchType::Local).is_ok() {
        "refs/heads/master"
    } else {
        "refs/heads/main"
    };
    r.set_head(default_ref).unwrap();
    r.checkout_head(Some(git2::build::CheckoutBuilder::new().force())).unwrap();

    // 故意乱序传入 [c3, c1] 测试拓扑排序 + 不连续警告
    let analysis = cherry_pick::analyze_cherry_pick(
        &repo_path,
        vec![c3.to_string(), c1.to_string()],
    )
    .await
    .unwrap();
    assert!(analysis.reordered);
    assert_eq!(analysis.ordered_commits[0].sha, c1.to_string());
    assert_eq!(analysis.ordered_commits[1].sha, c3.to_string());
    assert!(!analysis.is_contiguous);
    assert!(!analysis.gap_warnings.is_empty());

    // 连续批量拣选 c1 -> c2 -> c3
    let req = CherryPickBatchRequest {
        items: vec![
            CherryPickItemRequest { sha: c1.to_string(), mainline: None },
            CherryPickItemRequest { sha: c2.to_string(), mainline: None },
            CherryPickItemRequest { sha: c3.to_string(), mainline: None },
        ],
        no_commit: false,
        empty_strategy: "skip".to_string(),
        preserve_author: true,
    };
    let res = cherry_pick::execute_cherry_pick_batch(&repo_path, req, |_| {}).await.unwrap();
    assert_eq!(res.status, "completed");
    assert!(dir.path().join("f1.txt").exists());
    assert!(dir.path().join("f3.txt").exists());

    // 测试一键回滚
    cherry_pick::abort_and_rollback_cherry_pick(&repo_path).await.unwrap();
    assert!(!dir.path().join("f1.txt").exists());
    assert!(!dir.path().join("f3.txt").exists());
}

#[tokio::test]
async fn test_commit_patch_export_archive_and_revert() {
    use crate::git::commit;
    let (dir, r) = init_test_repo();
    let repo_path = dir.path().to_string_lossy().to_string();

    commit_file(&r, "base.txt", "init\n", "chore: base");
    let c1 = commit_file(&r, "feat.txt", "hello gitmach\n", "feat: add feat.txt");

    let patch_path = dir.path().join("c1.patch");
    commit::create_patch(&repo_path, &c1.to_string(), patch_path.to_str().unwrap())
        .await
        .unwrap();
    let patch_txt = fs::read_to_string(&patch_path).unwrap();
    assert!(patch_txt.contains("feat: add feat.txt"));

    let export_path = dir.path().join("c1_changes.txt");
    commit::export_commit_changes(&repo_path, &c1.to_string(), export_path.to_str().unwrap())
        .await
        .unwrap();
    assert!(fs::read_to_string(&export_path).unwrap().contains("feat.txt"));

    let zip_path = dir.path().join("snapshot.zip");
    commit::archive_commit(&repo_path, &c1.to_string(), zip_path.to_str().unwrap())
        .await
        .unwrap();
    assert!(fs::metadata(&zip_path).unwrap().len() > 0);

    commit::revert_commit(&repo_path, &c1.to_string(), false)
        .await
        .unwrap();
    assert!(!dir.path().join("feat.txt").exists());

    // 测试 __HEAD__ 当前分支历史过滤
    let head_page = commit::get_commit_history(
        &repo_path,
        0,
        50,
        Some("__HEAD__".to_string()),
        None,
    )
    .unwrap();
    assert_eq!(head_page.commits.len(), 3);
}

#[tokio::test]
async fn test_remote_rename_and_conflict_strategies() {
    use crate::git::remote;
    let (dir, r) = init_test_repo();
    let repo_path = dir.path().to_string_lossy().to_string();

    // 1. 测试远端重命名
    remote::add_remote(&repo_path, "origin", "https://example.com/a/b.git")
        .await
        .unwrap();
    remote::rename_remote(&repo_path, "origin", "upstream")
        .await
        .unwrap();
    let list = remote::list_remotes(&repo_path).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "upstream");

    // 2. 构造真实合并冲突并测试 4 种冲突解决策略
    let base = commit_file(&r, "c.txt", "base\n", "base");
    let base_commit = r.find_commit(base).unwrap();
    r.branch("side", &base_commit, false).unwrap();

    commit_file(&r, "c.txt", "ours content\n", "ours");

    r.set_head("refs/heads/side").unwrap();
    r.checkout_head(Some(git2::build::CheckoutBuilder::new().force())).unwrap();
    commit_file(&r, "c.txt", "theirs content\n", "theirs");

    let main_ref = if r.find_branch("master", git2::BranchType::Local).is_ok() {
        "refs/heads/master"
    } else {
        "refs/heads/main"
    };
    r.set_head(main_ref).unwrap();
    r.checkout_head(Some(git2::build::CheckoutBuilder::new().force())).unwrap();

    // merge side 会触发冲突
    assert!(merge_rebase::merge_branch(&repo_path, "side", "normal").await.is_err());
    assert_eq!(merge_rebase::get_conflicts(&repo_path).unwrap().len(), 1);

    // 使用他人版本解决冲突
    merge_rebase::resolve_conflicts_with_strategy(&repo_path, vec!["c.txt".into()], "theirs")
        .await
        .unwrap();
    assert_eq!(fs::read_to_string(dir.path().join("c.txt")).unwrap().trim(), "theirs content");
    assert!(merge_rebase::get_conflicts(&repo_path).unwrap().is_empty());

    // 标记为未解决
    merge_rebase::resolve_conflicts_with_strategy(&repo_path, vec!["c.txt".into()], "mark-unresolved")
        .await
        .unwrap();
    assert_eq!(merge_rebase::get_conflicts(&repo_path).unwrap().len(), 1);

    // 使用我的版本解决冲突并标记为已解决
    merge_rebase::resolve_conflicts_with_strategy(&repo_path, vec!["c.txt".into()], "ours")
        .await
        .unwrap();
    assert_eq!(fs::read_to_string(dir.path().join("c.txt")).unwrap().trim(), "ours content");
    assert!(merge_rebase::get_conflicts(&repo_path).unwrap().is_empty());
}
