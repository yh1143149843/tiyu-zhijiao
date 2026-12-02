-- 005_class_contacts.sql
-- 《体育智教》班级增加班主任 / 辅导员联系方式(均可留空)

ALTER TABLE classes ADD COLUMN teacher_name TEXT;      -- 班主任姓名
ALTER TABLE classes ADD COLUMN teacher_phone TEXT;      -- 班主任电话
ALTER TABLE classes ADD COLUMN counselor_name TEXT;     -- 辅导员姓名
ALTER TABLE classes ADD COLUMN counselor_phone TEXT;    -- 辅导员电话
