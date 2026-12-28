# git-preserving-reset Specification

## Purpose
定义仓库清除旧内容并重建时必须遵守的 Git 保护边界，确保历史、远程连接、分支上游和提交能力不被破坏。

## Requirements

### Requirement: 清理旧项目内容不得触及 Git 元数据

执行仓库重建时，系统 SHALL 删除旧项目源码、文档、工具、锁文件与构建产物，同时保留 `.git/` 目录完整不变，并保留流程所需的 `.codex/` 与 `openspec/` 目录及其中的规划、规格、审查和审批工件；这些流程工件不作为旧项目源码删除。

#### Scenario: 执行全量内容清理
- **WHEN** 开始清除旧项目内容
- **THEN** 旧 crate、`docs/`、`tools/`、`tasks.md`、旧锁文件和未跟踪构建产物被移除，且 `.git/` 未被删除或改写，`.codex/` 与 `openspec/` 中的流程工件保持完整

#### Scenario: 清理后检查可见内容
- **WHEN** 清理动作结束
- **THEN** 仓库根目录只保留 `.git/`、`.codex/`、`openspec/` 以及随后创建的新项目文件，不再存在旧实现目录

### Requirement: 保留既有远程与分支上游

重建过程 SHALL 保持 `origin` 远程地址为 `https://github.com/ceco3000/rust-gui.git`，并保持 `main` 分支的 `remote=origin`、`merge=refs/heads/main`；不得删除远程、改名分支或重写既有提交历史。

#### Scenario: 核对远程地址
- **WHEN** 清理或创建文件后执行 `git remote get-url origin`
- **THEN** 输出为 `https://github.com/ceco3000/rust-gui.git`

#### Scenario: 核对分支上游
- **WHEN** 执行 `git config --get branch.main.remote` 与 `git config --get branch.main.merge`
- **THEN** 分别返回 `origin` 与 `refs/heads/main`

### Requirement: 重建后的工作区仍可提交

实现完成时，工作区 SHALL 呈现为可检查、可暂存、可提交的正常 Git 改动；在最终交付用户明确批准前不得创建提交或推送到远程。

#### Scenario: 检查改动可提交性
- **WHEN** 完成实现并执行 `git status --short`、`git diff --check`、`git fsck --full` 与 `git var GIT_AUTHOR_IDENT`
- **THEN** `git status` 显示预期的删除与新增，`git diff --check` 退出码为 0，`git fsck --full` 退出码为 0，且能解析出有效的提交身份

#### Scenario: 验收前不自动提交
- **WHEN** 实现与验证完成但尚未获得最终交付批准
- **THEN** `HEAD` 仍指向原有提交，且没有向任何远程推送新引用
