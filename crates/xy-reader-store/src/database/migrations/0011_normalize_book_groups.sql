-- VS-17：修正旧版可能写入的真实保留名/非法分组名行；不删除用户成员关系。
-- 「全部」「默认」改为虚拟只读汇总，DB 中不再保留同名真实行。
UPDATE book_groups
SET name = '旧分组-' || substr(id, 1, 8),
    updated_at = updated_at
WHERE trim(name) IN ('全部', '默认')
   OR trim(name) = ''
   OR length(trim(name)) > 12;
