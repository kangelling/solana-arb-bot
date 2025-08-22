# Solana 套利机器人

这是一个基于 Solana 区块链的套利机器人，使用 Jupiter Aggregator API 来检测和执行套利机会。

## 功能

### 1. Jupiter Aggregator API 接口模块
- 实现了与 Jupiter Aggregator API 的通信
- 支持获取报价和路径信息
- 包含错误处理和日志记录

### 2. 机会检测器 (Opportunity Detector)
- 检测 Solana 区块链上的套利机会
- 支持配置多个代币对进行检测
- 可配置最小利润阈值

## 模块结构

```
src/
├── jupiter/          # Jupiter Aggregator API 接口模块
├── detector/         # 机会检测器模块
├── main.rs          # 主程序入口
```

## 安装和运行

1. 克隆仓库：
   ```
   git clone <repository-url>
   ```

2. 进入项目目录：
   ```
   cd solana-arbitrage-bot
   ```

3. 运行程序：
   ```
   cargo run
   ```

## 配置

可以在 `src/main.rs` 中配置以下参数：
- 要检测的代币对列表
- 最小利润阈值
- 基础交易金额

## 依赖

- `solana-sdk` 和 `solana-client`：用于与 Solana 区块链交互
- `reqwest`：用于 HTTP 请求
- `tokio`：用于异步运行时
- `serde` 和 `serde_json`：用于序列化和反序列化
- `anyhow`：用于错误处理
- `dotenv`：用于环境变量管理

## 许可证

MIT
