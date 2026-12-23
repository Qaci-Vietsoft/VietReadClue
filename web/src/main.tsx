import "@fontsource/be-vietnam-pro/400.css";
import "@fontsource/be-vietnam-pro/500.css";
import "@fontsource/be-vietnam-pro/600.css";
import "@fontsource/be-vietnam-pro/700.css";
import "@fontsource/be-vietnam-pro/800.css";
import "./styles.css";

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BrowserRouter } from "react-router-dom";
import { App } from "./App";
import { ServerStatusProvider } from "./serverStatus";
import { applyTheme, storedTheme } from "./theme";

// Đặt giao diện sáng/tối trước khi vẽ lần đầu, để không nháy màu.
applyTheme(storedTheme());

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <BrowserRouter>
      {/* Hỏi /api/health một lần khi tải: biểu ngữ giả lập, "đang khởi động máy chủ" (T28). */}
      <ServerStatusProvider>
        <App />
      </ServerStatusProvider>
    </BrowserRouter>
  </StrictMode>,
);
