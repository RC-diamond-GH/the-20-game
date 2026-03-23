# 20 Questions (LLM vs LLM)

一个有趣的命令行应用：让你看着两个 AI 互相玩经典的“20个问题”游戏。

在这个游戏里，你只需要在命令行提供一个“目标事物”（比如“猫”），然后：
- **提问者 LLM** 会根据这个目标不断的猜问题，并保留对整个对话的记忆。
- **判定者 LLM** 会扮演你的角色，每轮只看“目标”和“当前问题”，且被严格限制只能回答：`是`、`否`、`或许是`、`或许不是`、`不知道` 或 `你赢了`。
- 如果提问者在指定轮数内猜中目标，游戏结束；轮数耗尽仍未猜出，游戏同样结束。

> 判定者默认使用 DeepSeek V3（deepseek-chat）。
> 提问者可以使用任何兼容 OpenAI API 格式的模型或 Gemini 系列模型。

## 快速开始

### 1. 配置文件

复制示例配置文件并根据需要修改。默认情况下程序会在当前目录寻找 `config.yaml`。

```bash
cp config.example.yaml config.yaml
```

打开 `config.yaml`，你可以看到有两个预设的提问者供应商（`openai_compatible` 和 `gemini`），以及固定的判定者 `judge`。你需要确保对应的 API 密钥环境变量（如 `OPENAI_API_KEY`、`DEEPSEEK_API_KEY` 等）在运行前已被正确设置。

### 2. 运行游戏

使用 `cargo run --` 启动游戏，必须提供的参数是 `目标事物`、`提问者提供商`和`提问者模型`。

**使用 OpenAI 兼容模型作为提问者：**

```bash
export OPENAI_API_KEY="sk-..."
export DEEPSEEK_API_KEY="sk-..."

cargo run -- "钢琴" \
  --asker-provider openai_compatible \
  --asker-model gpt-4o-mini
```

**使用 Gemini 作为提问者：**

```bash
export GEMINI_API_KEY="AIza..."
export DEEPSEEK_API_KEY="sk-..."

cargo run -- "太阳系" \
  --asker-provider gemini \
  --asker-model gemini-2.0-flash
```

### 3. 可选参数

你可以通过 `--max-rounds` 改变最大提问轮数，或者通过 `--config` 指定其他位置的配置文件。

```bash
cargo run -- "微波炉" \
  --config ./my-config.yaml \
  --asker-provider openai_compatible \
  --asker-model claude-3-5-sonnet-20241022 \
  --max-rounds 30
```

运行 `cargo run -- --help` 查看所有可用的命令行参数。
