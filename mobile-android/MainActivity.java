package com.tiyu.zhijiao.mobile;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Build;
import android.view.WindowInsets;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Toast;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

public class MainActivity extends Activity {
    private static final String HOST = "appassets.androidplatform.net";
    private static final int PICK = 1, SAVE = 2;
    private WebView web;
    private ValueCallback<Uri[]> selection;
    private String pendingBackup;

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        web = new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.getSettings().setAllowFileAccess(false);
        web.getSettings().setAllowContentAccess(true);
        web.addJavascriptInterface(new FileExport(), "TiyuAndroid");
        web.setWebViewClient(new WebViewClient() {
            @Override public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest req) {
                Uri url = req.getUrl();
                if (!"https".equals(url.getScheme()) || !HOST.equals(url.getHost())) return null;
                String p = url.getPath();
                if (p == null || !p.matches("/assets/[a-zA-Z0-9.-]+")) return new WebResourceResponse("text/plain", "UTF-8", null);
                String name = p.substring("/assets/".length());
                String mime = name.endsWith(".html") ? "text/html" : name.endsWith(".js") ? "text/javascript"
                    : name.endsWith(".css") ? "text/css" : name.endsWith(".png") ? "image/png" : "application/manifest+json";
                try { return new WebResourceResponse(mime, "UTF-8", getAssets().open(name)); }
                catch (IOException e) { return new WebResourceResponse("text/plain", "UTF-8", null); }
            }
            @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
                Uri url = req.getUrl();
                if ("https".equals(url.getScheme()) && HOST.equals(url.getHost())) return false;
                if (req.isForMainFrame() && "https".equals(url.getScheme())) {
                    try { startActivity(new Intent(Intent.ACTION_VIEW, url)); } catch (Exception ignored) {}
                }
                return true;
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> callback, FileChooserParams params) {
                if (selection != null) selection.onReceiveValue(null);
                selection = callback;
                try { startActivityForResult(params.createIntent(), PICK); }
                catch (Exception e) { selection = null; callback.onReceiveValue(null); }
                return true;
            }
        });
        if (Build.VERSION.SDK_INT >= 30) {
            web.setOnApplyWindowInsetsListener((view, insets) -> {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                return insets;
            });
        }
        setContentView(web);
        web.loadUrl("https://" + HOST + "/assets/index.html");
    }

    final class FileExport {
        @JavascriptInterface public void saveBackup(String contents) {
            if (contents == null || contents.length() > 12000000) return;
            runOnUiThread(() -> {
                if (pendingBackup != null) return;
                pendingBackup = contents;
                Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("application/json").putExtra(Intent.EXTRA_TITLE, "体育智教-手机端备份.json");
                try { startActivityForResult(intent, SAVE); }
                catch (Exception e) { pendingBackup = null; }
            });
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent intent) {
        super.onActivityResult(request, result, intent);
        if (request == PICK && selection != null) {
            selection.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(result, intent));
            selection = null;
        }
        if (request == SAVE && pendingBackup != null) {
            String contents = pendingBackup;
            pendingBackup = null;
            if (result != RESULT_OK || intent == null || intent.getData() == null) return;
            try (OutputStream output = getContentResolver().openOutputStream(intent.getData())) {
                if (output == null) throw new IOException("File unavailable");
                output.write(contents.getBytes(StandardCharsets.UTF_8));
                Toast.makeText(this, "备份已保存", Toast.LENGTH_SHORT).show();
            } catch (IOException e) {
                Toast.makeText(this, "备份保存失败", Toast.LENGTH_SHORT).show();
            }
        }
    }
}
