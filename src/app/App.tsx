import { useEffect, useState } from "react";
import { commands, type AppInfo } from "../lib/bindings";

/// 골격 확인용 화면. 경계가 통하는지만 보여준다.
export default function App() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    commands
      .appInfo()
      .then(setInfo)
      .catch((e) => setError(String(e)));
  }, []);

  return (
    <main className="flex h-screen flex-col items-center justify-center gap-2 bg-neutral-950 text-neutral-100">
      <h1 className="text-2xl font-semibold">nanomia-ade</h1>
      {error && <p role="alert">경계 호출 실패: {error}</p>}
      {info && (
        <dl className="grid grid-cols-[auto_auto] gap-x-4 text-sm text-neutral-400">
          <dt>name</dt>
          <dd>{info.name}</dd>
          <dt>version</dt>
          <dd>{info.version}</dd>
          <dt>platform</dt>
          <dd>{info.platform}</dd>
        </dl>
      )}
    </main>
  );
}
