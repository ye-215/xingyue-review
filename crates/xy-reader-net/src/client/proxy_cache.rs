use super::*;

pub(super) struct ProxiedCache {
    pub(super) generation: u64,
    pub(super) clients: HashMap<String, reqwest::Client>,
}

pub(super) fn client_for(
    client: &NetClient,
    request: &NetRequest,
) -> Result<reqwest::Client, NetError> {
    let generation = client.inner.proxy.generation();
    // 请求级合法 http(s)/socks5(h) 代理优先于全局策略；socks4/非法在解析阶段记 issue 后回退全局。
    if let Some(raw) = request.options.proxy.as_deref() {
        if let Ok(normalized) = xy_reader_model::normalize_proxy_url(raw) {
            let key = format!("request:{normalized}");
            return cached_proxy_client(client, key, generation, ProxyBuild::Manual(&normalized));
        }
    }
    match client.inner.proxy.snapshot() {
        ProxyPolicy::System => Ok(client.inner.http.clone()),
        ProxyPolicy::Direct => {
            cached_proxy_client(client, "direct".to_string(), generation, ProxyBuild::Direct)
        }
        ProxyPolicy::Manual(url) => {
            let key = format!("manual:{url}");
            cached_proxy_client(client, key, generation, ProxyBuild::Manual(&url))
        }
    }
}

pub(super) fn cached_proxy_client(
    client: &NetClient,
    key: String,
    generation: u64,
    build: ProxyBuild<'_>,
) -> Result<reqwest::Client, NetError> {
    if let Ok(cache) = client.inner.proxied.lock() {
        if cache.generation == generation {
            if let Some(cached) = cache.clients.get(&key) {
                return Ok(cached.clone());
            }
        }
    }
    let built = build_client(&client.inner.config, build)?;
    if let Ok(mut cache) = client.inner.proxied.lock() {
        if cache.generation != generation {
            cache.clients.clear();
            cache.generation = generation;
        }
        if cache.clients.len() >= 8 && !cache.clients.contains_key(&key) {
            cache.clients.clear();
        }
        cache.clients.insert(key, built.clone());
    }
    Ok(built)
}
