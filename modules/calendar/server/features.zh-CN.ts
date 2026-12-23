// AI feature names and descriptions in Simplified Chinese.
import type { FeatureTranslation } from "@open-workspace/server-core/models";

export default {
  "calendar.scheduling": {
    name: "日历智能排程助手",
    description: "为一对一或多人会议的安排和改期推荐时段、会议室和草稿。仅向模型发送共同空闲时段、会议室容量、各地点匿名人数和用户的请求。",
  },
} satisfies Record<string, FeatureTranslation>;
