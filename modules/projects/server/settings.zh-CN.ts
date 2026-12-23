import type { SettingTranslation } from "@open-workspace/core/configuration";

export default {
  "projects.managerVisibility": {
    label: "允许组织架构上级只读查看下属项目",
    description: "开启后，组织架构中的直属与隔级上级可以只读查看团队成员的项目，便于统筹进展与复盘；所有关联云盘文件、历史快照与 OA 审批仍严格遵循查看者本人的实时访问权限。",
  },
} satisfies Record<string, SettingTranslation>;
