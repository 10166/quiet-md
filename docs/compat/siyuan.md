# 思源笔记

> 初稿（2026-12-02），2026-12-06 数据库改为导成数据表。导入是单向的：读思源数据，写成 Quiet 的 DocxXML 文档，不写回 `.sy`。原数据不动。

## 输入

| 输入 | 状态 | 代码 | 测试 |
|---|---|---|---|
| 工作空间 / `data/` / 单个笔记本文件夹 | 导入转换 | `crates/core/src/siyuan/mod.rs:121-160` | `the_fixture_workspace_imports_exactly_as_expected` |
| `.sy.zip` 导出 | 导入转换（不支持 Zip64） | `siyuan/zip.rs` | `a_sy_zip_export_imports_like_its_notebook`、`a_packed_zip_unpacks_to_the_same_files_and_skips_escapes` |
| 思源导出的 Markdown | 走 Markdown 导入，先清理 `{: …}`、`((id "文字"))`、`#tag#`、`{{SELECT}}` | `siyuan/markdown.rs`、`src/transfer.rs:187` | `siyuan_markdown_becomes_plain_markdown`、`other_markdown_is_left_alone` |
| 自动发现 `~/SiYuan`、`workspace.json` | 有 | `src/import_sources.rs:115-125` | — |
| 拖入：工作空间、笔记本文件夹、`.sy.zip` 拖到文件夹页空白处、文件夹卡片、侧栏文件夹 | 走思源导入（单个拖入时） | `src/transfer.rs` `import_paths_then`、`src/folder_card.rs` `FileDrop`、`src/sidebar_drop.rs` | 手测脚本（见下） |
| CLI `quiet import <路径>` | 与 GUI 同一套导入，JSON 报告含 `tables`、`table_losses` | `crates/cli/src/library.rs` `import_any` | `parity::imports_folders_and_siyuan` |

## 块与特性

| 特性 | 状态 | 结果 | 代码（mod.rs） | 测试（siyuan::tests） |
|---|---|---|---|---|
| 标题（含折叠）、段落 | 导入转换（无损） | — | `:527` | `paragraph_and_heading` |
| 列表、有序、任务（勾选、嵌套、折叠） | 导入转换（无损） | — | `:534`、`:631` | `lists_ordered_bullet_task_and_folded_items` |
| 引用、分隔线、数学块 | 导入转换（无损） | — | `:542-551` | `quote_callout_and_divider`、`code_math_and_html` |
| 代码块（语言） | 导入转换（无损） | mermaid 照常渲染 | `:703` | `code_math_and_html` |
| 表格（表头、对齐、列宽、合并单元格） | 导入转换（无损） | — | `:713` | `tables_keep_header_alignment_widths_and_merges` |
| 标注 | 导入转换 | 类型→图标和颜色，标题变成粗体首行 | `:657` | `quote_callout_and_divider` |
| 超级块 | 导入转换（部分降级） | 横排→分栏；竖排→顺排；栏中栏拍平并记入报告 | `:682` | `superblocks_become_columns_or_follow_each_other` |
| 图表代码（echarts、graphviz、plantuml、abc、flowchart、mindmap、smiles） | 降级 | 源码留在代码块，不渲染 | `:707` | `code_math_and_html` |
| HTML 块 | 降级 | html 代码块 | `:552` | `code_math_and_html` |
| iframe、挂件 | 降级 | 链接文字 | `:553` | `tabs_mindmaps_iframes_and_unknown_blocks_keep_their_content` |
| 音视频、附件 | 导入转换 | 附件卡片，文件复制到 `.assets/files/` | `:791` | `images_and_attachments_are_copied` |
| 图片（宽度、对齐、标题） | 导入转换（无损） | 复制到 `.assets` | `:872` | 同上 |
| 块引用 `((id))` → 文档 / 标题 | 导入转换 | 文档提及 / `doc#标题` 链接 | `:920`、`:985` | `references_to_documents_headings_and_blocks` |
| 块引用 → 普通块 | 降级 | 链到所在文档（Quiet 暂无块级链接），记入报告 | 同上 | 同上 |
| 嵌入块 `{{…}}` 按 ID | 降级 | 静态复制（最多 3 层） | `:808` | `embeds_copy_their_blocks_or_keep_their_query` |
| 嵌入块按 SQL 查询 | 降级 | 说明行 + SQL 代码块 | `:808` | 同上 |
| 标签 `#x#` | 降级 | 文字 `#x`（与 Obsidian 一样无标签功能） | `:914` | `inline_marks` |
| 行内标记：粗斜下划删、代码、行内公式 | 导入转换（无损） | — | `:895-925` | `inline_marks` |
| 高亮 `mark`、文字/背景颜色、块颜色 | 导入转换 | 映射到 Quiet 调色板 | `:350`、`:599`、`:906` | `colors_map_to_the_palette` |
| kbd、上下标、其他行内 HTML、自定义表情、PDF 标注引用 | 降级 | 行内代码或文字 | `:895-925` | `inline_marks` |
| 行内备注 memo | 降级 | 文字后加灰色「（备注）」 | — | `inline_marks` |
| 属性视图数据库（`storage/av/*.json`） | 导入转换 | **数据表**：有关联的数据库合成一个 `.sqlite`，放在第一个显示它的文档所在笔记本文件夹；原位置嵌入对应的表和视图（`custom-sy-av-view`）。做不成文件时退回静态表格 | `siyuan/table.rs`、`mod.rs` `data_tables` | `the_fixture_workspace_imports_exactly_as_expected`、`table::tests::*` |
| 数据库字段：主键、文本、数字（千分位、百分比、货币）、日期（含时间）、单选、多选、网址、邮箱、电话、复选框、资源、创建/更新时间、行号 | 导入转换 | 对应字段类型和格式；选项颜色映射到调色板；记录创建/修改时间从行 ID、`createdAt`、`updatedAt` | `table.rs` `build` | 同上 |
| 绑定文档的行 | 导入转换 | 主键后加「文档」列（笔记链接）；绑定到普通块的只留文字，记 `bound-block` | 同上 | 同上 |
| 关联、汇总 | 导入转换 | 关联（含双向）→ 链接字段；汇总 → 查找字段（计数/求和/平均/最小/最大/去重/全部值）；中位数等没有的算法列出全部值，记 `rollup:<算法>`；关联到没导入的数据库 → 文字 | 同上 | 同上、`what_has_no_counterpart_falls_back_and_is_counted` |
| 日期范围、资源里的网址 | 降级 | 后面加「（结束）」日期列、「（链接）」文字列 | 同上 | 同上 |
| 模板、位置字段 | 降级 | 导入时的文字 | 同上 | 同上 |
| 视图：表格、看板、日历 | 导入转换 | 列顺序、隐藏、列宽、冻结、筛选（含相对日期、介于）、排序、分组、列底统计；看板按单选分组，日历用日期/结束列 | `table.rs` `view` | 同上 |
| 视图：画廊、列表 | 降级 | 表格视图（画廊用高行） | 同上 | 同上 |
| 混用且/或的筛选组、没有对应的筛选条件、按区间分组、条件着色、中位数等统计 | 降级 | 去掉或取最接近的，计入导入报告「数据表」一节 | 同上 | 同上 |
| 文档图标、题头图 | 导入转换 | 图标、封面 | `:380`、`:484`、`:499` | `attributes_icon_and_times` |
| 创建/修改时间 | 导入转换 | 从 ID 和 `updated` | `:296` | 同上 |
| 自定义属性（custom-*、name、alias、memo、bookmark、tags） | 降级 | 文末折叠的「思源笔记属性」H2 下的表格；只取顶层块 | `:504-514` | 同上 |
| 闪卡、日记标记、`custom-sy-*` | 缺失（有意丢弃） | — | `:509` | — |
| 模板 `data/templates` | 缺失 | 不读 | `:191-193` | — |
| 子文档层级、`sort.json` 排序 | 导入转换（无损） | 子文档 | `:189` | `the_fixture_workspace_imports_exactly_as_expected` |
| 页签、思维导图、脚注、未知块 | 降级 | 粗体标签 + 内容 / 列表 / `[^n]` 文字 / 子块或文字 | `:564-595` | `tabs_mindmaps_iframes_and_unknown_blocks_keep_their_content` |

真实数据冒烟：`siyuan_smoke`（默认忽略，`FDL_SIYUAN_DIR` 指向数据）。

## 主要缺口

1. 数据库：画廊视图、条件着色、混合筛选组还没有对应做法（数据表侧加了再接）。
2. 块引用到普通块只能链到文档 → 需要 Quiet 的块级链接（`block_ref.rs` 现状待核）。
3. 嵌入块是静态复制 → 有块级嵌入后改为活引用。
4. 标签 → 等 Quiet 有标签。
5. 闪卡、模板不导入（产品上是否需要待定）。

## 反馈

（待归档）

## 格式跟踪

| 日期 | 变化 | 影响 |
|---|---|---|
| — | 待记：当前适配的思源版本号（`.sy` 的 `Spec` 字段） | — |
