import { useCallback, useEffect, useMemo, useState } from "react";
import SceneBackgroundPicker from "../components/SceneBackgroundPicker";
import TestConnectionModal, {
  type TestProgressStep,
} from "../components/TestConnectionModal";
import { useToast } from "../context/ToastContext";
import { api } from "../lib/api";
import type { SceneId } from "../lib/sceneBackgrounds";
import type {
  ApiKeyEntry,
  DataRootInfo,
  LlmConfig,
  LlmProfile,
  ProviderPreset,
} from "../lib/types";

const MODELS_CACHE_KEY = "ai-writer-provider-models";
const PROFILE_LABELS: Record<string, string> = {
  planner: "规划 · planner",
  writer: "写作 · writer",
  reviewer: "审校 · reviewer",
};

type Props = {
  sceneId: SceneId;
  onSceneChange: (id: SceneId) => void;
};

type TestModalState = {
  open: boolean;
  profileName: string;
  providerId: string;
  model: string;
  done: boolean;
  ok?: boolean;
  resultMessage: string;
  steps: TestProgressStep[];
};

const INITIAL_TEST_MODAL: TestModalState = {
  open: false,
  profileName: "",
  providerId: "",
  model: "",
  done: false,
  resultMessage: "",
  steps: [],
};

/** 与后端 test_llm_profile 超时一致 */
const TEST_WAIT_SECONDS = 10;

function loadModelsCache(): Record<string, string[]> {
  try {
    const raw = localStorage.getItem(MODELS_CACHE_KEY);
    if (raw) return JSON.parse(raw) as Record<string, string[]>;
  } catch {
    /* ignore */
  }
  return {};
}

function saveModelsCache(cache: Record<string, string[]>) {
  localStorage.setItem(MODELS_CACHE_KEY, JSON.stringify(cache));
}

function effectiveProfileSelection(
  p: LlmProfile,
  configuredProviders: string[],
  cache: Record<string, string[]>,
): { providerId: string; model: string } {
  const providerId = configuredProviders.includes(p.provider_id)
    ? p.provider_id
    : (configuredProviders[0] ?? p.provider_id);
  const models = modelOptionsFor(providerId, p.model, cache);
  const model =
    models.length === 0
      ? p.model
      : models.includes(p.model)
        ? p.model
        : models[0];
  return { providerId, model };
}

function modelOptionsFor(
  providerId: string,
  currentModel: string,
  cache: Record<string, string[]>,
): string[] {
  const listed = cache[providerId] ?? [];
  if (listed.length === 0) return [];
  if (currentModel && !listed.includes(currentModel)) {
    return [currentModel, ...listed];
  }
  return listed;
}

function fixProfilesForConfiguredKeys(
  config: LlmConfig,
  keyList: ApiKeyEntry[],
  cache: Record<string, string[]>,
): LlmConfig {
  if (keyList.length === 0) return config;
  const allowed = keyList.map((k) => k.provider_id);
  let profiles = { ...config.profiles };
  let changed = false;
  for (const [name, profile] of Object.entries(profiles)) {
    if (!allowed.includes(profile.provider_id)) {
      const fallback = allowed[0];
      const models = cache[fallback] ?? [];
      profiles = {
        ...profiles,
        [name]: {
          ...profile,
          provider_id: fallback,
          model: models[0] ?? profile.model,
        },
      };
      changed = true;
    } else {
      const models = cache[profile.provider_id] ?? [];
      if (models.length > 0 && !models.includes(profile.model)) {
        profiles = {
          ...profiles,
          [name]: { ...profile, model: models[0] },
        };
        changed = true;
      }
    }
  }
  return changed ? { ...config, profiles } : config;
}

function delay(ms: number) {
  return new Promise<void>((r) => setTimeout(r, ms));
}

export default function SettingsPage({ sceneId, onSceneChange }: Props) {
  const [cfg, setCfg] = useState<LlmConfig | null>(null);
  const [dataRoot, setDataRoot] = useState<DataRootInfo | null>(null);
  const [dataRootInput, setDataRootInput] = useState("");
  const [migratingRoot, setMigratingRoot] = useState(false);
  const [keys, setKeys] = useState<ApiKeyEntry[]>([]);
  const [presets, setPresets] = useState<ProviderPreset[]>([]);
  const [modelCache, setModelCache] = useState<Record<string, string[]>>(
    loadModelsCache,
  );
  const [showAdd, setShowAdd] = useState(false);
  const [addPresetId, setAddPresetId] = useState("");
  const [addKey, setAddKey] = useState("");
  const [fetchingModels, setFetchingModels] = useState<string | null>(null);
  const [testModal, setTestModal] = useState<TestModalState>(INITIAL_TEST_MODAL);
  const [testWaitCountdown, setTestWaitCountdown] = useState<number | null>(
    null,
  );
  const toast = useToast();

  const configuredProviders = useMemo(
    () => keys.map((k) => k.provider_id),
    [keys],
  );

  const providerLabel = useCallback(
    (providerId: string) =>
      keys.find((k) => k.provider_id === providerId)?.label ?? providerId,
    [keys],
  );

  const refresh = useCallback(() => {
    Promise.all([
      api.loadLlmConfig(),
      api.getDataRootInfo(),
      api.listApiKeys(),
      api.listApiProviderPresets(),
    ])
      .then(([loadedCfg, dataRootInfo, keyList, presetList]) => {
        const cache = loadModelsCache();
        setCfg(fixProfilesForConfiguredKeys(loadedCfg, keyList, cache));
        setDataRoot(dataRootInfo);
        setDataRootInput(dataRootInfo.current_root);
        setKeys(keyList);
        setPresets(presetList);
      })
      .catch(console.error);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const configuredIds = useMemo(
    () => new Set(keys.map((k) => k.ref_name)),
    [keys],
  );

  useEffect(() => {
    if (showAdd && !addPresetId && presets.length > 0) {
      setAddPresetId(presets[0].id);
    }
  }, [showAdd, addPresetId, presets]);

  async function applyModelsCache(
    providerId: string,
    models: string[],
    keyList: ApiKeyEntry[],
  ) {
    const cache = { ...loadModelsCache(), [providerId]: models };
    saveModelsCache(cache);
    setModelCache(cache);
    setCfg((prev) =>
      prev ? fixProfilesForConfiguredKeys(prev, keyList, cache) : prev,
    );
  }

  async function fetchProviderModels(
    providerId: string,
    keyListOverride?: ApiKeyEntry[],
  ) {
    const r = await api.fetchProviderModels(providerId);
    await applyModelsCache(providerId, r.models, keyListOverride ?? keys);
    return r;
  }

  async function submitAdd() {
    if (!addPresetId || !addKey.trim()) {
      toast.error("请选择类型并填写 API Key");
      return;
    }
    const isFirstKey = keys.length === 0;
    const savedPresetId = addPresetId;
    try {
      await api.addApiKey(savedPresetId, addKey.trim());
      setAddKey("");
      setShowAdd(false);

      const [loadedCfg, keyList] = await Promise.all([
        api.loadLlmConfig(),
        api.listApiKeys(),
      ]);
      const cache = loadModelsCache();
      setKeys(keyList);
      setCfg(fixProfilesForConfiguredKeys(loadedCfg, keyList, cache));

      if (isFirstKey) {
        setFetchingModels(savedPresetId);
        try {
          const r = await fetchProviderModels(savedPresetId, keyList);
          toast.success(
            `API Key 已保存，已自动拉取 ${r.models.length} 个可选模型`,
            { prominent: true, duration: 5500 },
          );
        } catch (e) {
          toast.info("API Key 已保存；自动拉取模型失败，请点「更新模型」");
          toast.error(String(e));
        } finally {
          setFetchingModels(null);
        }
      } else {
        toast.success("API Key 已保存到系统密钥链", { prominent: true });
      }
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function removeKey(refName: string) {
    if (!confirm(`确定删除 ${refName} 的 API Key？`)) return;
    try {
      await api.removeApiKey(refName);
      toast.info("API Key 已删除");
      setModelCache((prev) => {
        const next = { ...prev };
        delete next[refName];
        saveModelsCache(next);
        return next;
      });
      refresh();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function saveConfig() {
    if (!cfg) return;
    try {
      await api.saveLlmConfig(cfg);
      toast.success("模型配置已保存", { prominent: true, duration: 5500 });
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function refreshProviderModels(providerId: string) {
    setFetchingModels(providerId);
    try {
      const r = await fetchProviderModels(providerId);
      toast.success(`${providerLabel(providerId)}：${r.message}`);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setFetchingModels(null);
    }
  }

  function setTestStep(
    steps: TestProgressStep[],
    id: string,
    status: TestProgressStep["status"],
  ): TestProgressStep[] {
    return steps.map((s) => (s.id === id ? { ...s, status } : s));
  }

  async function testProfile(
    profileName: string,
    providerId: string,
    model: string,
  ) {
    if (!cfg) return;
    const p = cfg.profiles[profileName];
    if (!p) return;

    if (!configuredProviders.includes(providerId)) {
      toast.error("请先在上方配置该服务商的 API Key");
      return;
    }
    if ((modelCache[providerId]?.length ?? 0) === 0) {
      toast.error(`请先对 ${providerLabel(providerId)} 点击「更新模型」`);
      return;
    }
    if (!model.trim()) {
      toast.error("请先选择要测试的模型");
      return;
    }

    let steps: TestProgressStep[] = [
      { id: "check", label: "检查 API Key 与服务商", status: "active" },
      { id: "send", label: "发送测试消息", status: "pending" },
      { id: "wait", label: "等待模型回复", status: "pending" },
    ];

    setTestModal({
      open: true,
      profileName,
      providerId,
      model,
      done: false,
      resultMessage: "",
      steps,
    });
    setTestWaitCountdown(null);

    try {
      await delay(250);
      steps = setTestStep(steps, "check", "done");
      steps = setTestStep(steps, "send", "active");
      setTestModal((m) => ({ ...m, steps: [...steps] }));

      await delay(200);
      steps = setTestStep(steps, "send", "done");
      steps = setTestStep(steps, "wait", "active");
      setTestWaitCountdown(TEST_WAIT_SECONDS);
      setTestModal((m) => ({ ...m, steps: [...steps] }));

      const r = await api.testLlmProfile(profileName, providerId, model);

      steps = setTestStep(steps, "wait", r.ok ? "done" : "error");
      setTestWaitCountdown(null);
      setTestModal({
        open: true,
        profileName,
        providerId,
        model,
        done: true,
        ok: r.ok,
        resultMessage: r.ok
          ? `测试成功：${r.message}`
          : `测试失败：${r.message}`,
        steps,
      });
    } catch (e) {
      steps = setTestStep(steps, "wait", "error");
      setTestWaitCountdown(null);
      setTestModal({
        open: true,
        profileName,
        providerId,
        model,
        done: true,
        ok: false,
        resultMessage: String(e),
        steps,
      });
    }
  }

  function closeTestModal() {
    setTestWaitCountdown(null);
    setTestModal(INITIAL_TEST_MODAL);
  }

  function updateProfile(name: string, patch: Partial<LlmProfile>) {
    if (!cfg) return;
    const prev = cfg.profiles[name];
    if (!prev) return;
    const nextProfile = { ...prev, ...patch };
    if (patch.provider_id && patch.provider_id !== prev.provider_id) {
      const models = modelCache[patch.provider_id] ?? [];
      if (models.length > 0) {
        nextProfile.model = models.includes(prev.model)
          ? prev.model
          : models[0];
      }
    }
    setCfg({
      ...cfg,
      profiles: { ...cfg.profiles, [name]: nextProfile },
    });
  }

  async function applyDataRootChange() {
    const target = dataRootInput.trim();
    if (!target) {
      toast.error("请填写目标 .awa 路径，或点“恢复默认”");
      return;
    }
    setMigratingRoot(true);
    try {
      const next = await api.setDataRoot(target);
      setDataRoot(next);
      setDataRootInput(next.current_root);
      refresh();
      toast.success("数据目录已迁移并切换", { prominent: true });
    } catch (e) {
      toast.error(String(e));
    } finally {
      setMigratingRoot(false);
    }
  }

  async function resetDataRootToDefault() {
    setMigratingRoot(true);
    try {
      const next = await api.setDataRoot("");
      setDataRoot(next);
      setDataRootInput(next.current_root);
      refresh();
      toast.success("已恢复默认数据目录并完成迁移", { prominent: true });
    } catch (e) {
      toast.error(String(e));
    } finally {
      setMigratingRoot(false);
    }
  }

  const scenePanel = (
    <div className="card tavern-panel settings-scene-panel">
      <h2>场景背景</h2>
      <p className="muted">
        切换主界面氛围（酒馆、校园、教堂、废土等）。选择会保存在本机。
      </p>
      <SceneBackgroundPicker sceneId={sceneId} onChange={onSceneChange} />
    </div>
  );

  if (!cfg) {
    return (
      <div className="settings-page tavern-page">
        {scenePanel}
        <div className="card tavern-panel">加载配置…</div>
      </div>
    );
  }

  const testingBusy = testModal.open && !testModal.done;

  return (
    <div className="settings-page tavern-page">
      {scenePanel}
      <TestConnectionModal
        open={testModal.open}
        title={`测试 · ${PROFILE_LABELS[testModal.profileName] ?? testModal.profileName}`}
        subtitle={
          testModal.providerId
            ? `${providerLabel(testModal.providerId)} / ${testModal.model}`
            : undefined
        }
        steps={testModal.steps}
        done={testModal.done}
        ok={testModal.ok}
        resultMessage={testModal.resultMessage}
        waitCountdown={testWaitCountdown}
        onClose={closeTestModal}
      />

      <div className="card tavern-panel">
        <h2>数据目录</h2>
        <p className="muted">
          默认存放在用户目录下 <code>.awa</code>。切换路径后会自动迁移小说、配置等本地数据。
        </p>
        <div className="field">
          <label>.awa 路径</label>
          <input
            type="text"
            value={dataRootInput}
            onChange={(e) => setDataRootInput(e.target.value)}
            placeholder={dataRoot?.default_root ?? "例如：D:\\.awa"}
            disabled={migratingRoot}
          />
        </div>
        <div className="api-key-add-actions">
          <button
            type="button"
            disabled={migratingRoot}
            onClick={() => void applyDataRootChange()}
          >
            {migratingRoot ? "迁移中…" : "迁移并切换"}
          </button>
          <button
            type="button"
            className="secondary"
            disabled={migratingRoot}
            onClick={() => void resetDataRootToDefault()}
          >
            恢复默认（~/.awa）
          </button>
        </div>
        {dataRoot && (
          <p className="muted">
            当前：{dataRoot.current_root}
            {dataRoot.using_default ? "（默认）" : "（自定义）"}
          </p>
        )}
      </div>

      <div className="card tavern-panel">
        <h2>API Key</h2>
        <p className="muted">
          支持 OpenAI、Claude、Gemini、Grok、DeepSeek、火山方舟、通义、智谱、Kimi、硅基流动等（OpenAI
          兼容接口）。密钥仅存本机密钥链；保存首个 Key 后会自动拉取模型列表。
        </p>

        {keys.length === 0 && !showAdd && (
          <p className="muted">尚未添加任何 API Key。</p>
        )}

        <ul className="api-key-list">
          {keys.map((k) => (
            <li key={k.ref_name} className="api-key-item">
              <div className="api-key-item-head">
                <div>
                  <strong className="api-key-label">{k.label}</strong>
                  <span className="muted api-key-kind">
                    {k.kind} · {k.base_url}
                  </span>
                  {modelCache[k.provider_id]?.length ? (
                    <span className="muted api-key-model-count">
                      已缓存 {modelCache[k.provider_id].length} 个模型
                    </span>
                  ) : null}
                </div>
                <span className="badge-ok">已配置</span>
              </div>
              <div className="api-key-item-actions">
                <button
                  type="button"
                  className="secondary"
                  disabled={fetchingModels !== null || testingBusy}
                  onClick={() => void refreshProviderModels(k.provider_id)}
                >
                  {fetchingModels === k.provider_id ? "拉取中…" : "更新模型"}
                </button>
                <button
                  type="button"
                  className="secondary"
                  disabled={testingBusy}
                  onClick={() => removeKey(k.ref_name)}
                >
                  删除
                </button>
              </div>
            </li>
          ))}
        </ul>

        {showAdd ? (
          <div className="api-key-add-form">
            <h3>添加 API Key</h3>
            <div className="field">
              <label>服务商类型</label>
              <select
                className="provider-preset-select"
                value={addPresetId}
                onChange={(e) => setAddPresetId(e.target.value)}
              >
                <optgroup label="国际">
                  {presets
                    .filter((p) =>
                      [
                        "openai",
                        "anthropic",
                        "google",
                        "xai",
                        "mistral",
                        "groq",
                        "openrouter",
                        "cohere",
                      ].includes(p.id),
                    )
                    .map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.label}
                        {configuredIds.has(p.id) ? "（覆盖）" : ""}
                      </option>
                    ))}
                </optgroup>
                <optgroup label="国内 / 中文">
                  {presets
                    .filter((p) =>
                      [
                        "deepseek",
                        "volcengine",
                        "moonshot",
                        "zhipu",
                        "dashscope",
                        "siliconflow",
                        "baichuan",
                        "minimax",
                        "lingyi",
                      ].includes(p.id),
                    )
                    .map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.label}
                        {configuredIds.has(p.id) ? "（覆盖）" : ""}
                      </option>
                    ))}
                </optgroup>
                <optgroup label="本地">
                  {presets
                    .filter((p) => p.id === "ollama")
                    .map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.label}
                        {configuredIds.has(p.id) ? "（覆盖）" : ""}
                      </option>
                    ))}
                </optgroup>
              </select>
            </div>
            <div className="field">
              <label>API Key</label>
              <input
                type="password"
                placeholder="粘贴 Key"
                value={addKey}
                onChange={(e) => setAddKey(e.target.value)}
                autoComplete="off"
              />
            </div>
            <div className="api-key-add-actions">
              <button type="button" onClick={() => void submitAdd()}>
                保存
              </button>
              <button
                type="button"
                className="secondary"
                onClick={() => {
                  setShowAdd(false);
                  setAddKey("");
                }}
              >
                取消
              </button>
            </div>
          </div>
        ) : (
          <button
            type="button"
            className="api-key-add-btn"
            onClick={() => setShowAdd(true)}
          >
            + 添加 API Key
          </button>
        )}

      </div>

      {keys.length > 0 && (
      <div className="card tavern-panel">
        <h2>角色模型</h2>
        <p className="muted">
          仅能选择已配置 API Key 且已「更新模型」的服务商与型号。
        </p>
        {Object.entries(cfg.profiles).map(([name, p]) => {
            const { providerId, model } = effectiveProfileSelection(
              p,
              configuredProviders,
              modelCache,
            );
            const models = modelOptionsFor(providerId, model, modelCache);
            const hasList = models.length > 0;
            const canTest =
              hasList && configuredProviders.includes(providerId) && !!model;
            return (
              <div key={name} className="profile-block profile-model-row">
                <label className="profile-model-label">
                  {PROFILE_LABELS[name] ?? name}
                </label>
                <select
                  className="profile-provider-select"
                  value={providerId}
                  onChange={(e) =>
                    updateProfile(name, { provider_id: e.target.value })
                  }
                  disabled={testingBusy}
                >
                  {configuredProviders.map((pid) => (
                    <option key={pid} value={pid}>
                      {providerLabel(pid)}
                    </option>
                  ))}
                </select>
                <select
                  className="profile-model-select"
                  value={model}
                  onChange={(e) => updateProfile(name, { model: e.target.value })}
                  disabled={!hasList || testingBusy}
                  title={
                    hasList
                      ? undefined
                      : `请对 ${providerLabel(providerId)} 点击「更新模型」`
                  }
                >
                  {hasList ? (
                    models.map((m) => (
                      <option key={m} value={m}>
                        {m}
                      </option>
                    ))
                  ) : (
                    <option value="">请先更新模型列表</option>
                  )}
                </select>
                <button
                  type="button"
                  className="secondary profile-test-btn"
                  disabled={!canTest || testingBusy}
                  onClick={() => void testProfile(name, providerId, model)}
                >
                  测试
                </button>
              </div>
            );
          })}
        <button
          type="button"
          disabled={testingBusy}
          onClick={() => void saveConfig()}
        >
          保存模型配置
        </button>
      </div>
      )}
    </div>
  );
}
