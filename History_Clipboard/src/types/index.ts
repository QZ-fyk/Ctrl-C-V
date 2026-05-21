/** 0 = plain text, 1 = rich text, 2 = image */
export type ContentType = 0 | 1 | 2;

export interface ClipItem {
  id: number;
  content_type: ContentType;
  plain_text: string | null;
  rich_text: string | null;
  image_path: string | null;
  thumb_path: string | null;
  is_pinned: boolean;
  created_at: string;
  note: string;
  keep_forever: boolean;
}

export interface AppSettings {
  retention_days: number; // 0 = forever
  max_items: number;
  launch_at_startup: boolean;
}

export type RetentionOption = {
  label: string;
  value: number; // days, 0 = forever
};
