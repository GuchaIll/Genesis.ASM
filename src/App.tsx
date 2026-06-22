import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import CyberTerminal from "./CyberTerminal";
import LoadingScreen from "./LoadingScreen";
import MainMenu from "./MainMenu";
import Intercom from "./Intercom";
import "./App.css";


function FpsDisplay() {

  const [fps, setFps] = useState(0);

  // 使用useEffect设置定时器在组件挂载时启动
  useEffect(() => {
    // 创建定时器每秒更新一次FPS
    const timer = setInterval(async () => {
      const currentFps = await invoke("get_average_frame_rate");
      setFps(currentFps as number);
    }, 1000);

    // 组件卸载时清理定时器
    return () => clearInterval(timer);
  }, []); // 空依赖数组表示只在挂载时运行一次

  return (
    <div>
      FPS: {fps}
    </div>
  );
}


type View = "loading" | "menu" | "monitor";

function App() {
  const [view, setView] = useState<View>("loading");

  if (view === "loading") {
    return <LoadingScreen onComplete={() => setView("menu")} />;
  }

  if (view === "menu") {
    return <MainMenu onEnter={() => setView("monitor")} />;
  }

  return (
    <>
      <div style={{ position: "absolute", top: "10px", right: "10px", zIndex: 60 }}>
        <FpsDisplay />
      </div>

      <CyberTerminal />
      <Intercom />
    </>
  );
}

export default App;
