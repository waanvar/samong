use samong::{
    eval::{self, Question, QuestionSet},
    indexer, ops, search,
};
use std::fs;

#[test]
fn scripts_match_inside_sentences_and_preserve_order() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let cases = [
        ("我们喜欢数据库管理", "数据库"),
        ("今日は日本語を学ぶ", "日本語"),
        ("ຂ້ອຍຮັກພາສາລາວ", "ພາສາ"),
        ("ខ្ញុំស្រឡាញ់ភាសាខ្មែរ", "ភាសា"),
        ("မြန်မာဘာသာစကား", "ဘာသာ"),
        ("हिन्दी किताब", "हिन्दी"),
    ];
    for (i, (body, _)) in cases.iter().enumerate() {
        fs::write(root.join(format!("{i}.md")), body).unwrap();
    }
    indexer::reindex(root, false).unwrap();
    for (i, (_, q)) in cases.iter().enumerate() {
        let hits = search::query(root, q).unwrap();
        assert_eq!(
            hits.first().map(|h| h.key.clone()),
            Some(format!("{i}.md")),
            "{q}"
        );
    }
    assert!(search::query(root, "库据").unwrap().is_empty());
}

#[test]
fn status_belongs_to_frontmatter_only() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    fs::write(
        root.join("past.md"),
        "---\r\nstatus: superseded # old\r\nsuperseded_by: [[New]]\r\n---\r\nuniqueexample",
    )
    .unwrap();
    fs::write(
        root.join("current.md"),
        "uniqueexample\n---\nstatus: superseded\n---",
    )
    .unwrap();
    indexer::reindex(root, false).unwrap();
    let hits = ops::search_vault(root, "uniqueexample", &Default::default()).unwrap();
    assert_eq!(hits.len(), 2);
    for h in hits {
        assert_eq!(
            h.superseded_by.as_deref(),
            (h.key == "past.md").then_some("[[New]]")
        );
    }
}

#[test]
fn retrieval_baseline() -> anyhow::Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let cases = [
        (
            "recovery",
            "Restore a database from backup",
            "backup",
            "How can I recover lost records?",
        ),
        ("auth", "Sign in with a password", "password", "วิธีเข้าสู่ระบบ"),
        (
            "invoice",
            "ใบแจ้งหนี้สำหรับการชำระเงิน",
            "ชำระเงิน",
            "How do I pay the bill?",
        ),
        (
            "rail",
            "รถไฟออกจากสถานีทุกเช้า",
            "รถไฟ",
            "When does the train leave?",
        ),
    ];
    let mut set = QuestionSet { questions: vec![] };
    for (key, body, literal, meaning) in cases {
        let path = format!("{key}.md");
        fs::write(root.join(&path), body)?;
        for q in [literal, meaning] {
            set.questions.push(Question {
                ask: q.into(),
                answers: vec![path.clone()],
            });
        }
    }
    set.questions.push(Question {
        ask: "volcanology".into(),
        answers: vec![],
    });
    indexer::reindex(root, false)?;
    let report = eval::run(root, &set, 3, None)?;
    println!(
        "lexical hit@1={} hit@3={} n={} MRR={} noise={}",
        report.hits_at(1),
        report.hits_at(3),
        report.answerable(),
        report.mrr(),
        report.noise()
    );
    assert!(report.hits_at(1) >= 4);
    assert_eq!(report.noise(), 0);
    #[cfg(feature = "semantic")]
    if std::env::var_os("SAMONG_EVAL_LOCAL_E5").is_some() {
        samong::semantic::embed_vault(&samong::scope::Scope::load(root)?, false, false)?;
        for (floor, hybrid) in eval::sweep(root, &set, 3, &[0.75, 0.8, 0.85, 0.9])? {
            println!(
                "hybrid floor={floor:?} hit@1={} hit@3={} n={} MRR={} noise={}",
                hybrid.hits_at(1),
                hybrid.hits_at(3),
                hybrid.answerable(),
                hybrid.mrr(),
                hybrid.noise()
            );
            assert!(hybrid.outcomes.iter().all(|o| o.best_cosine.is_some()));
        }
    }
    Ok(())
}
