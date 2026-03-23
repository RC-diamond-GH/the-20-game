use anyhow::{Context, Result, bail};

use crate::adapters::AskerAdapter;
use crate::judge::Judge;
use crate::types::{JudgeAnswer, QaTurn};

pub async fn run_game(
    asker: &(dyn AskerAdapter + Send + Sync),
    judge: &(dyn Judge + Send + Sync),
    target: &str,
    asker_model: &str,
    max_rounds: u8,
) -> Result<()> {
    if max_rounds == 0 {
        bail!("max_rounds 必须大于 0");
    }

    println!("=== 20 个问题（LLM 自玩）===");
    println!("目标事物: {target}");
    println!("提问者模型: {asker_model}");
    println!("最大轮数: {max_rounds}");
    println!();

    let mut history: Vec<QaTurn> = Vec::new();
    for round in 1..=max_rounds {
        let rounds_left = max_rounds - round + 1;
        let raw_question = asker
            .ask_next_question(&history, rounds_left, asker_model)
            .await
            .with_context(|| format!("第 {round} 轮提问失败"))?;
        let question = normalize_question(&raw_question);
        if question.is_empty() {
            bail!("第 {round} 轮提问为空");
        }

        let answer = judge
            .judge_question(target, &question)
            .await
            .with_context(|| format!("第 {round} 轮判定失败"))?;

        println!("[第 {round}/{max_rounds} 轮]");
        println!("Q: {question}");
        println!("A: {}", answer.as_cn());
        println!();

        history.push(QaTurn { question, answer });

        if answer == JudgeAnswer::YouWin {
            println!("游戏结束：提问者已猜中目标。");
            return Ok(());
        }
    }

    println!("游戏结束：{max_rounds} 轮用尽，未猜中目标。");
    Ok(())
}

pub fn normalize_question(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use async_trait::async_trait;
    use std::sync::Mutex;

    use super::{normalize_question, run_game};
    use crate::adapters::AskerAdapter;
    use crate::judge::Judge;
    use crate::types::{JudgeAnswer, QaTurn};

    struct FakeAsker {
        questions: Vec<String>,
        cursor: Mutex<usize>,
    }

    #[async_trait]
    impl AskerAdapter for FakeAsker {
        async fn ask_next_question(&self, _history: &[QaTurn], _rounds_left: u8, _model: &str) -> Result<String> {
            let mut idx = self.cursor.lock().expect("lock cursor");
            let out = self
                .questions
                .get(*idx)
                .cloned()
                .unwrap_or_else(|| "它是电子产品吗？".to_string());
            *idx += 1;
            Ok(out)
        }
    }

    struct FakeJudge {
        answers: Vec<JudgeAnswer>,
        cursor: Mutex<usize>,
    }

    #[async_trait]
    impl Judge for FakeJudge {
        async fn judge_question(&self, _target: &str, _question: &str) -> Result<JudgeAnswer> {
            let mut idx = self.cursor.lock().expect("lock cursor");
            let out = self
                .answers
                .get(*idx)
                .copied()
                .unwrap_or(JudgeAnswer::Unknown);
            *idx += 1;
            Ok(out)
        }
    }

    #[test]
    fn normalize_question_uses_first_non_empty_line() {
        let got = normalize_question("\n  \n  它有电吗？\n第二行");
        assert_eq!(got, "它有电吗？");
    }

    #[tokio::test]
    async fn run_game_stops_when_you_win() {
        let asker = FakeAsker {
            questions: vec!["它是 CPU 吗？".to_string(), "第二个问题".to_string()],
            cursor: Mutex::new(0),
        };
        let judge = FakeJudge {
            answers: vec![JudgeAnswer::YouWin],
            cursor: Mutex::new(0),
        };

        let result = run_game(&asker, &judge, "CPU", "test-model", 20).await;
        assert!(result.is_ok());
        assert_eq!(*asker.cursor.lock().expect("lock cursor"), 1);
        assert_eq!(*judge.cursor.lock().expect("lock cursor"), 1);
    }

    #[tokio::test]
    async fn run_game_uses_max_rounds_limit() {
        let asker = FakeAsker {
            questions: vec!["Q1".to_string(), "Q2".to_string(), "Q3".to_string()],
            cursor: Mutex::new(0),
        };
        let judge = FakeJudge {
            answers: vec![JudgeAnswer::No, JudgeAnswer::MaybeNo],
            cursor: Mutex::new(0),
        };

        let result = run_game(&asker, &judge, "CPU", "test-model", 2).await;
        assert!(result.is_ok());
        assert_eq!(*asker.cursor.lock().expect("lock cursor"), 2);
        assert_eq!(*judge.cursor.lock().expect("lock cursor"), 2);
    }

    #[tokio::test]
    async fn run_game_rejects_zero_rounds() {
        let asker = FakeAsker {
            questions: vec!["Q1".to_string()],
            cursor: Mutex::new(0),
        };
        let judge = FakeJudge {
            answers: vec![JudgeAnswer::No],
            cursor: Mutex::new(0),
        };

        let result = run_game(&asker, &judge, "CPU", "test-model", 0).await;
        assert!(result.is_err());
    }
}
