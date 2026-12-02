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
    write(revision,payload) {
      return request("/rest/v1/rpc/tiyu_save_snapshot",{method:"POST",body:{expected_revision:revision,snapshot:payload}});
    },
  };
}
