# Huzfapi 提供商协议库

本目录基于 [ProvidersPlugin/Agent2Providers 的 provider-protocol](https://github.com/ProvidersPlugin/Agent2Providers/tree/198b5051928c33426ff4fd63d486c84f9c5394af/crates/provider-protocol)，上游标签为 `v3.4.0`，库版本为 `0.2.1`。原作者与贡献记录见该提交。沿用上游 [GNU AGPL v3 许可证](LICENSE)。

2026-12-26 在 Huzfapi 中改为工作区依赖，调整了库名、说明与签名消息的命名空间。字段和分帧格式沿用上述提交。升级时需核对上游差异和插件签名测试，不要直接覆盖本地修改。
