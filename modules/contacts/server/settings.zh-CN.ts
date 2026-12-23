import type { SettingTranslation } from "@open-workspace/core/configuration";

export default {
  "contacts.otherContacts.autoCapture": {
    label: "自动保存“其他联系人”",
    description: "自动将成员发送邮件、共享文件或发送日历邀请的对象保存到其“其他联系人”列表中。",
  },
  "contacts.carddav.enabled": {
    label: "CardDAV 同步",
    description: "允许组织成员通过 CardDAV 在手机或桌面客户端同步个人联系人。",
  },
} satisfies Record<string, SettingTranslation>;
