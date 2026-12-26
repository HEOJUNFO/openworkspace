// Setting labels and descriptions in Simplified Chinese.
import type { SettingTranslation } from "@open-workspace/core/configuration";

export default {
  "localization.allowedUiLocales": {
    label: "可选界面语言",
    description: "成员可以选择的语言标签列表。",
  },
  "localization.catalogMode": {
    label: "语言包来源",
    description: "内置模式下，组织可以修改已通过校审的语言的译文。受管理模式下，组织还可以为待校审的语言发布译文。",
    options: { "bundled": "内置语言包", "managed": "受管理的语言包" },
  },
  "localization.fallbackUiLocale": {
    label: "后备语言",
    description: "请求的界面语言不可用时使用的后备语言。",
  },
  "localization.currencyDisplay": {
    label: "货币显示方式",
    description: "设置金额原币种的显示方式，不进行汇率换算。",
    options: { symbol: "货币符号", code: "币种代码", name: "货币名称", narrowSymbol: "简短货币符号" },
  },
  "localization.defaultCurrency": {
    label: "默认币种",
    description: "新建申请、表单和审批模板时默认使用的币种。未设置时，按格式地区确定。已有金额的币种不变。",
  },
  "localization.followDevice": {
    label: "跟随此设备",
    description: "组织允许时，使用设备时区显示个人内容。",
  },
  "localization.formatLocale": {
    label: "格式地区",
    description: "数字、日期和其他值的格式约定。没有选择时，跟随每个人的界面语言。",
  },
  "localization.timeZone": {
    label: "时区",
    description: "用于显示时间和新建内容的默认 IANA 时区。",
  },
  "localization.uiLocale": {
    label: "界面语言",
    description: "菜单和消息使用的语言。",
  },
} satisfies Record<string, SettingTranslation>;
