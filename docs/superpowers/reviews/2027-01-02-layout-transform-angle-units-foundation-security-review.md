# 受限编译期角度单位基础安全审查报告

- 日期：2027-01-02
- Reviewer：`ECC security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查对象：`layout-transform-angle-units-foundation`，生产代码改动限定于 `rgui-macros/src/css.rs` 的受限编译期角度单位解析与展开
- 审查日志：`/tmp/rgui-transform-angle-units-verify-20270102/final2/`

## 1. 威胁面与输入边界

- 外部输入仅在 Rust 编译期进入过程宏，不接受运行期字符串、网络数据、文件路径、环境变量或动态库；运行期仍只执行展开后的原生 Rust 代码。
- `rotate`、`skew`、`skewX`、`skewY` 共享严格角度解析：去外围 ASCII 空白后，只允许可选单个符号、至少一位 ASCII 数字、至多一个小数点和紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`。拒绝内部空白、裸数字、`%`、其他单位、错误大小写、表达式、`calc()`、科学计数法、多符号/多小数点、`NaN`/`inf`、畸形括号、逗号/嵌套参数、无空白相邻函数与超容量列表。
- 解析失败返回标准 `syn::Error` 与具体属性/函数语境诊断，不 panic、不 `unwrap()` 外部输入、不生成回退代码或运行期解析分支；未扩大宏输入到任意 token 流或动态求值。

## 2. 数值与内存安全

- 换算统一使用 `f64` 中间值并依次检查原始值、换算结果与 `f64 → f32` 最终结果有限；拒绝非有限、溢出与不可表示输入，避免无穷值/畸形数值载荷进入公开模型。
- 负零在解析出口统一归 `+0.0`；`f64` 到 `f32` 只有显式 `as` 转换且已有前后置有限性检查，不涉及 `unsafe` 或未检查位级重解释。
- 严格语法限制数值长度、单个符号与单个小数点，单位仅四个固定字面量；无递归解析、无用户控制分配、无外部缓冲区、无明显资源耗尽或 panic 路径。既有 `f32` 有限钳制、旋转归一和仿射奇异/不可逆保护保持有效。
- 极端有限角、溢出 `f32`、零缩放、奇异矩阵、反射与不可逆列表继续由既有布局/仿射/命中管线处理，不可逆节点不可见且不可命中，不产生越界索引、非法显示命令或伪造命中。

## 3. 架构红线与供应链

- 无 `unsafe`，workspace `unsafe_code = "deny"` 不变；无运行期 CSS/几何解析器、解释器、JIT、VM 或 tracing GC；无后端协议、动态着色器、uniform/storage 变化，`UNIFORM_SIZE = 112` 保持不变。
- 无新依赖、无反向 DAG 边、无 `Cargo.toml`/`Cargo.lock` 变化；`cargo metadata --no-deps --format-version 1` 保持 `11 packages / 11 workspace members`。
- 成熟库评估覆盖 `cssparser`、`lightningcss`、`euclid`、`kurbo`，许可证均兼容但均不引入：前两者与禁止运行期 CSS 解析架构红线冲突，后两者不能提供受限语法或替代既有仿射/精确凸几何契约；因此仅扩展现有过程宏，无新增供应链攻击面。

## 4. 隐私、输出与验证

- 变更不读写用户数据、不访问网络、文件系统、凭据、Cookie 或浏览器状态；输出仅为编译期展开的 `f32` 字面量与测试/文档产物。
- CPU、GPU 与无窗口 runtime 共享同一最终仿射；无新增 GPU 数据边界或跨进程接口。专项 GPU 测试真实执行且日志无 `SKIP`、`GpuUnavailable` 或 `GPU unavailable`。
- 最终日志确认格式、Clippy、全量 workspace 测试（`202` 组、`833 passed`）、workspace-checks（`12` 组、`27 passed`）、语言/Cpu/Gpu/runtime 专项、vertical-slice、metadata、目标目录大小（`2.47 GiB`）、活动 OpenSpec 严格校验与 `git diff --check` 均退出 `0`；全规格严格校验退出 `1` 的历史警告未伪报为通过。
- 设计文档中旋转预归一矛盾按既有源码/测试语义决议为 `rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0`，`skew` 保持非周期；已批准规格未改动，决议已写入验证记录、ECC 审查与一致性报告。
- 修复了本轮两处 `needless_lifetimes` Clippy 告警并保留历史常量 `57.295_78` 分组写法；未发现未解决安全问题或遗漏的拒绝路径。`ui = false`、`design_change = false`、`a11y_checked = false`，无需 UI 截图或无障碍审计。

## 5. 安全结论

改动遵守无 `unsafe`、无运行期解析器、无新依赖、无动态执行与确定性双后端约束；输入拒绝、数值有限性和不可逆保护充分。安全审查通过，未解决发现为 `0`。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
