export function connectCloud(project, key) {
  const endpoint = new URL(project.trim());
  if (endpoint.protocol !== "https:" || !/^[a-z0-9-]+\.supabase\.co$/.test(endpoint.hostname)
      || endpoint.username || endpoint.password || endpoint.port || endpoint.pathname !== "/" || endpoint.search || endpoint.hash) {
    throw new Error("请输入 Supabase 项目的 HTTPS 地址。");
  }
  key = key.trim();
  if (!key.startsWith("sb_publishable_")) throw new Error("请输入 sb_publishable_ 开头的公开项目密钥。");
  let accessToken = "";
  async function request(path, options) {
    const response = await fetch(endpoint.origin + path, {
      method: options?.method ?? "GET",
      credentials:"omit", cache:"no-store", redirect:"error",
      headers:{apikey:key, "Content-Type":"application/json", ...(accessToken ? {Authorization:"Bearer "+accessToken} : {})},
      body: options?.body ? JSON.stringify(options.body) : undefined,
    });
    const data = await response.json().catch(() => null);
    if (!response.ok) {
      if (data?.code === "40001") throw new Error("云端已有新修改，请重新读取云端版本后再处理。");
      if (response.status === 401 || response.status === 403) throw new Error("登录或访问未获授权，请核对账号与项目配置。");
      throw new Error("云同步服务返回错误（" + response.status + "）。");
    }
    return data;
  }
  return {
    async login(email,password) {
      const auth = await request("/auth/v1/token?grant_type=password", {method:"POST",body:{email,password}});
      if (!auth?.access_token || !auth?.user?.id) throw new Error("登录失败。");
      accessToken = auth.access_token;
      return auth.user.id;
    },
    async read() {
      const rows = await request("/rest/v1/tiyu_snapshots?select=revision,payload,updated_at&limit=1");
      return rows[0] ?? null;
    },
    async readTeaching() {
      const rows = await request("/rest/v1/tiyu_teaching_snapshots?select=revision,payload&limit=1");
      const remote = rows[0] ?? null;
      if (remote && (remote.payload?.version !== 1 || !validTeaching(remote.payload.documents))) {
        throw new Error("云端教学文档格式不适用当前版本。");
      }
      return remote;
    },
    writeTeaching(revision,documents) {
      if (!validTeaching(documents)) throw new Error("教学文档内容或数量超出同步范围。");
      const body = {expected_revision:revision,snapshot:{version:1,documents}};
      if (new TextEncoder().encode(JSON.stringify(body)).length > 3800000) {
        throw new Error("教学文档总大小超过云端同步上限。");
      }
      return request("/rest/v1/rpc/tiyu_save_teaching_snapshot",{method:"POST",body});
    },
    write(revision,payload) {
      return request("/rest/v1/rpc/tiyu_save_snapshot",{method:"POST",body:{expected_revision:revision,snapshot:payload}});
    },
  };
}

export function validTeaching(rows) {
  return Array.isArray(rows) && rows.length <= 20000 &&
    rows.every(row => row && typeof row.id === "string" && /^[0-9a-f]{32}$/.test(row.id) &&
      ["plan","summary"].includes(row.kind) && Number.isInteger(row.year) && row.year >= 1 && row.year <= 9999 &&
      Number.isInteger(row.month) && row.month >= 0 && row.month <= 12 &&
      typeof row.title === "string" && row.title.trim() && typeof row.content === "string" &&
      Number.isSafeInteger(row.updatedAt) && row.updatedAt >= 0 && row.updatedAt < Number.MAX_SAFE_INTEGER &&
      typeof row.deleted === "boolean") &&
    new Set(rows.map(row => row.kind + row.id)).size === rows.length;
}

export function mergeTeaching(local, remote) {
  const records = new Map(local.map(row => [row.kind + row.id, row]));
  for (const row of remote) {
    const key = row.kind + row.id;
    const old = records.get(key);
    if (!old || row.updatedAt > old.updatedAt) records.set(key, row);
    if (old && row.updatedAt === old.updatedAt &&
        ["title","content","year","month","deleted"].some(field => row[field] !== old[field])) {
      throw new Error("同一教学文档有冲突。请在保留正确内容的设备上重新保存该文档，再同步。");
    }
  }
  return [...records.values()];
}
