# v3.60.5

同步上游 v3.52.1 至 v3.60.4 及当前 main 的账号名称、额度预热修复，保留 Key 模型 Fast 与额度重置后恢复继承、xAI 额度刷新与推理强度记录、费用效率、统计模型筛选、速率估算和系统更新代理

## 新增功能

- 接入 Antigravity OAuth，支持授权与凭据导入、模型与额度管理，以及原生 GenAI、Responses、Chat Completions 和 Messages 调用
- 账号分组支持模型允许／拒绝列表、子代理权限和 Ultrafast 档位，已有分组默认允许全部模型和子代理
- API Key 支持批量编辑、生效与到期时间、近 7／30 天模型统计，以及日／周额度窗口对齐到参考账号
- 提示词改写支持按平台设置文本或正则规则、捕获组替换和匹配预览，Token 计数同步应用规则
- OpenAI 连接池、数据驻留和账号路由可在平台设置中在线调整
- 代理支持自定义 HTTPS 测试目标，账号支持自定义品牌图标，热点诊断支持按平台查看
- 客户端配置支持 OpenAI、xAI、Antigravity 和 CC Switch，隐私设置增加按账号与会话匿名化工作区

## 问题修复

- 改进 OpenAI WebSocket 建连、上传超时、续接恢复、生图账号回退和额度耗尽后的恢复判断
- 修复 Antigravity 跨模型思考签名、原生工具 ID、系统指令、网页搜索和模型分组额度的处理
- 改进 xAI 原生转发与客户端历史保留，继续定时刷新正常账号额度
- 请求记录支持按错误来源筛选并显示常见错误说明，账号排序和用量展示统一使用账号显示名称
- 修复重置卡消费后的周额度桶预热，减少重复持久化和数据库写入
- 更新界面组件与依赖，改善弹窗、表单、深色主题和截断文本展示

## 升级须知

- OpenAI 请求国家默认改为空值，数据驻留默认留空；升级会将已有“跟随位置”和驻留值 `us` 改为上述默认值，包括手动保存的同值设置，自定义国家、透传和其他驻留值保留；需要原值请在升级后到 OpenAI 平台设置重新保存
- YAML 中 `openai.residency`、`openai.account_routing_override` 和 `openai.ws_pool` 不再生效；请记录自定义值，在管理端重新保存并移除旧字段，连接池始终启用
- 未设有效期的已有 Key 保持长期有效；手动重置日／周预算后，从重置时起算 24 小时／7 天
- 管理 API 的客户端身份配置统一使用 `providerRequestProfiles`／`providerRequestProfileOverrides`，账号代理使用 `outboundProxyId`，亲和配置使用 `accountAffinity`／`sessionAffinityTtlHours`；保存运行设置须提交完整的新字段，调用相关能力的插件需按当前 SDK 适配
- 请使用 PostgreSQL 16 或更高版本；提供 Linux amd64 更新包和 [GHCR 镜像](https://github.com/xinnan-zhu/codex-proxy-rs/pkgs/container/codex-proxy-rs)

[上游变更对比](https://github.com/zyycn/codex-proxy-rs/compare/v3.52.0...329503d96)
