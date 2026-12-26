package com.huzfapi.mobile;

import android.os.SystemClock;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.Set;
import java.util.concurrent.atomic.AtomicBoolean;

final class ApkUpdateConnection {
    static boolean isWebsiteAsset(URL url) {
        if (!"https".equals(url.getProtocol())
            || (url.getPort() != -1 && url.getPort() != 443)
            || url.getUserInfo() != null || url.getRef() != null) {
            return false;
        }
        String host = url.getHost();
        String path = url.getPath();
        // GitHub Releases 的下载链接会重定向到下面两个 CDN 域名，且带签名查询参数；
        // 它们与 Rust 侧 core::update::website 的 github_cdn 白名单保持一致。
        if ("release-assets.githubusercontent.com".equalsIgnoreCase(host)
            || "objects.githubusercontent.com".equalsIgnoreCase(host)) return true;
        if (url.getQuery() != null) return false;
        if ("github.com".equalsIgnoreCase(host)) {
            return path.startsWith("/Mr-huzhifei/Huzfapi/releases/download/");
        }
        return false;
    }

    static HttpURLConnection open(String startUrl, long deadline,
        AtomicBoolean cancelled, Set<HttpURLConnection> connections) throws Exception {
        URL target = new URL(startUrl);
        for (int hop = 0; hop < 5; hop++) {
            if (cancelled.get() || Thread.currentThread().isInterrupted()) throw new Exception("已取消下载");
            if (!isWebsiteAsset(target)) throw new Exception("更新包只能从 Huzfapi 的 GitHub Releases 下载");
            HttpURLConnection connection = (HttpURLConnection) target.openConnection();
            connections.add(connection);
            try {
                connection.setRequestMethod("GET");
                connection.setConnectTimeout(remaining(deadline));
                connection.setReadTimeout(remaining(deadline));
                connection.setInstanceFollowRedirects(false);
                connection.setRequestProperty("User-Agent", "huzfapi-mobile");
                connection.setRequestProperty("Accept", "application/octet-stream");
                connection.setRequestProperty("Accept-Encoding", "identity");
                int status = connection.getResponseCode();
                if (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) {
                    String location = connection.getHeaderField("Location");
                    if (location == null || location.isEmpty()) throw new Exception("重定向缺少 Location");
                    target = new URL(target, location);
                    close(connection, connections);
                    continue;
                }
                connection.setReadTimeout(30_000);
                return connection;
            } catch (Exception error) {
                close(connection, connections);
                throw error;
            }
        }
        throw new Exception("重定向次数过多");
    }

    static int remaining(long deadline) throws Exception {
        long remaining = deadline - SystemClock.elapsedRealtime();
        if (remaining <= 0) throw new Exception("连接更新服务超时");
        return (int) Math.min(8_000, remaining);
    }

    static void close(HttpURLConnection connection, Set<HttpURLConnection> connections) {
        if (connection == null) return;
        connections.remove(connection);
        connection.disconnect();
    }
}
