use anyhow::{Result, bail};

#[derive(Debug, Clone)]
pub struct QaTurn {
    pub question: String,
    pub answer: JudgeAnswer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JudgeAnswer {
    Yes,
    No,
    MaybeYes,
    MaybeNo,
    Unknown,
    YouWin,
}

impl JudgeAnswer {
    pub fn as_cn(self) -> &'static str {
        match self {
            Self::Yes => "是",
            Self::No => "否",
            Self::MaybeYes => "或许是",
            Self::MaybeNo => "或许不是",
            Self::Unknown => "不知道",
            Self::YouWin => "你赢了",
        }
    }

    pub fn from_cn(s: &str) -> Result<Self> {
        match s.trim() {
            "是" => Ok(Self::Yes),
            "否" => Ok(Self::No),
            "或许是" => Ok(Self::MaybeYes),
            "或许不是" => Ok(Self::MaybeNo),
            "不知道" => Ok(Self::Unknown),
            "你赢了" => Ok(Self::YouWin),
            other => bail!("判定者返回了无效值: {other}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::JudgeAnswer;

    #[test]
    fn maps_all_answers_round_trip() {
        let values = [
            JudgeAnswer::Yes,
            JudgeAnswer::No,
            JudgeAnswer::MaybeYes,
            JudgeAnswer::MaybeNo,
            JudgeAnswer::Unknown,
            JudgeAnswer::YouWin,
        ];
        for value in values {
            let parsed = JudgeAnswer::from_cn(value.as_cn()).expect("should parse mapped value");
            assert_eq!(parsed, value);
        }
    }

    #[test]
    fn rejects_invalid_answer() {
        let err = JudgeAnswer::from_cn("不确定");
        assert!(err.is_err());
    }
}
