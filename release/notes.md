# v3.64.0

同步上游 v3.60.5 至 v3.64.0，保留本 fork 的 Key 模型 Fast、额度重置后恢复继承、xAI 额度刷新、费用效率、统计模型筛选、速率估算及更新代理

## 新增功能

- 账号与分组支持每日排班，可配置非值班会话和额度提前收班策略
- xAI 与 Antigravity 支持 API Key 接入，Antigravity 增加 Google GenAI 上游能力
- 平台设置支持额度定时刷新，额度面板显示重置倒计时，系统支持确认后手动重启
- 用量记录和首页最近请求显示 OpenAI 点数使用标记，内置 GPT-6.3 Astra 标准／Fast 与 gpt-image-2.6 价目

## 优化改进

- 账号调度结合近期模型负载、自然额度重置与计划用卡时间
- 分组 Fast 按实际选中账号、上游模型及授权分组生效；Key 精确模型设置仍优先，请求显式覆盖优先级最高
- 改进 OpenAI SSE 增量历史、跨账号前缀缓存、WebSocket 连接与续接恢复，额度预热复用持久化安装身份
- 生成管理员 API Key 后默认遮罩，记录中的模型、路由、传输和推理强度图标增加说明

## 问题修复

- 订阅周期累计与额度预测排除已标记的点数请求，账号总用量继续包含点数消耗
- 修复 OpenAI 工具调用 ID、特殊工具名、工具结果图片和 GIF 编辑参数处理
- OpenAI 仅更新 OAuth Cookie 时保留有效套餐目录，减少模型短暂不可用和重复刷新
- Antigravity 有用量的额度窗口重置后自动复查，插件账号列表正确返回分组
- 修复密钥与用量列表筛选／翻页失败时的状态，备份创建和删除自动跟踪进度

## 升级须知

- OpenAI 会话和缓存标识改为按 Client Key 隔离，同一 Key 下跨账号的会话可被上游关联，升级后已有会话缓存可能需要重新建立
- 提供 Linux amd64 在线更新包及 [GHCR 镜像](https://github.com/xinnan-zhu/codex-proxy-rs/pkgs/container/codex-proxy-rs)

[上游变更对比](https://github.com/zyycn/codex-proxy-rs/compare/329503d96...570051987)
