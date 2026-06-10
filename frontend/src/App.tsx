import React, { useState } from 'react';
import { SqlEditor } from './components/SqlEditor';
import { PlanGraph } from './components/PlanGraph';
import { BenchmarkDashboard } from './components/BenchmarkDashboard';
import { executeQuery, getLogicalPlan, getPhysicalPlan, getBenchmarks } from './api';
import { LogicalPlanNode, PhysicalPlanNode, BenchmarkResult } from './types';
import { Server, BarChart3 } from 'lucide-react';

type Tab = 'logical' | 'physical' | 'benchmark';

export default function App() {
  const [sql, setSql] = useState('SELECT * FROM users WHERE age > 30;');
  const [activeTab, setActiveTab] = useState<Tab>('logical');
  const [logicalPlan, setLogicalPlan] = useState<LogicalPlanNode | undefined>();
  const [physicalPlan, setPhysicalPlan] = useState<PhysicalPlanNode | undefined>();
  const [benchmarks, setBenchmarks] = useState<BenchmarkResult[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleRunQuery = async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await executeQuery({ sql });
      setLogicalPlan(result);
      setActiveTab('logical');
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setLoading(false);
    }
  };

  const loadBenchmarks = async () => {
    setLoading(true);
    try {
      const results = await getBenchmarks();
      setBenchmarks(results);
      setActiveTab('benchmark');
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="flex h-screen bg-slate-950">
      <aside className="w-96 bg-slate-900 border-r border-slate-700 flex flex-col">
        <header className="px-4 py-3 border-b border-slate-700">
          <h1 className="text-xl font-bold text-indigo-400">Query Foundry</h1>
          <p className="text-xs text-slate-500 mt-1">Visualiseur de plans EXPLAIN ANALYZE</p>
        </header>

        <nav className="flex px-2 py-2 border-b border-slate-700">
          <button
            onClick={() => setActiveTab('logical')}
            className={`flex-1 px-3 py-1.5 text-sm font-medium rounded ${
              activeTab === 'logical' ? 'bg-slate-700 text-slate-200' : 'text-slate-400 hover:text-slate-200'
            } transition-colors`}
          >
            Plan Logique
          </button>
          <button
            onClick={() => setActiveTab('physical')}
            className={`flex-1 px-3 py-1.5 text-sm font-medium rounded ${
              activeTab === 'physical' ? 'bg-slate-700 text-slate-200' : 'text-slate-400 hover:text-slate-200'
            } transition-colors`}
          >
            Plan Physique
          </button>
          <button
            onClick={loadBenchmarks}
            className={`flex-1 px-3 py-1.5 text-sm font-medium rounded ${
              activeTab === 'benchmark' ? 'bg-slate-700 text-slate-200' : 'text-slate-400 hover:text-slate-200'
            } transition-colors`}
          >
            Benchmarks
          </button>
        </nav>

        <div className="flex-1 overflow-hidden">
          <SqlEditor value={sql} onChange={setSql} onRun={handleRunQuery} />
        </div>

        {error && (
          <div className="mx-3 mb-3 p-3 bg-red-900/50 border border-red-700 rounded-lg">
            <p className="text-sm text-red-300">{error}</p>
          </div>
        )}
      </aside>

      <main className="flex-1 overflow-hidden">
        {loading ? (
          <div className="flex items-center justify-center h-full">
            <div className="flex items-center gap-3 text-slate-400">
              <Server className="animate-pulse" />
              <span>Chargement...</span>
            </div>
          </div>
        ) : (
          <>
            {activeTab === 'logical' && <PlanGraph plan={logicalPlan} type="logical" />}
            {activeTab === 'physical' && <PlanGraph plan={physicalPlan} type="physical" />}
            {activeTab === 'benchmark' && <BenchmarkDashboard results={benchmarks} />}
          </>
        )}
      </main>
    </div>
  );
}