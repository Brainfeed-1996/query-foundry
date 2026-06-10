import React from 'react';
import {
  BarChart,
  Bar,
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Legend,
} from 'recharts';
import { BenchmarkResult, OperatorStats } from '@/types';

interface BenchmarkDashboardProps {
  results?: BenchmarkResult[];
  loading?: boolean;
}

export const BenchmarkDashboard: React.FC<BenchmarkDashboardProps> = ({ results, loading }) => {
  if (loading) {
    return (
      <div className="p-6 space-y-4">
        <div className="h-64 bg-slate-800 rounded-lg animate-pulse" />
        <div className="h-64 bg-slate-800 rounded-lg animate-pulse" />
      </div>
    );
  }

  if (!results || results.length === 0) {
    return (
      <div className="flex items-center justify-center h-full text-slate-500">
        Aucun résultat de benchmark disponible
      </div>
    );
  }

  const chartData = results.map((r) => ({
    name: r.queryId.slice(0, 8),
    latence: r.avgLatencyMs,
    throughput: r.throughputQps,
  }));

  const operatorData = results
    .flatMap((r) => r.operatorStats)
    .reduce<Record<string, OperatorStats>>((acc, op) => {
      if (!acc[op.operator]) {
        acc[op.operator] = {
          operator: op.operator,
          count: 0,
          totalTimeMs: 0,
          avgRows: 0,
          minTimeMs: op.minTimeMs,
          maxTimeMs: op.maxTimeMs,
        };
      }
      acc[op.operator].count += op.count;
      acc[op.operator].totalTimeMs += op.totalTimeMs;
      return acc;
    }, {});

  const operatorChartData = Object.values(operatorData).map((op) => ({
    ...op,
    avgTime: op.totalTimeMs / op.count,
  }));

  return (
    <div className="p-4 space-y-6">
      <div className="bg-slate-800 rounded-lg p-4">
        <h3 className="text-sm font-medium text-slate-300 mb-3">Latence moyenne par requête</h3>
        <ResponsiveContainer width="100%" height={200}>
          <BarChart data={chartData}>
            <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
            <XAxis dataKey="name" stroke="#94a3b8" fontSize={12} />
            <YAxis stroke="#94a3b8" fontSize={12} />
            <Tooltip
              contentStyle={{ backgroundColor: '#1e293b', border: '1px solid #6366f1' }}
              labelStyle={{ color: '#e2e8f0' }}
            />
            <Bar dataKey="latence" fill="#6366f1" name="Latence (ms)" />
          </BarChart>
        </ResponsiveContainer>
      </div>

      <div className="bg-slate-800 rounded-lg p-4">
        <h3 className="text-sm font-medium text-slate-300 mb-3">Débit par requête</h3>
        <ResponsiveContainer width="100%" height={200}>
          <LineChart data={chartData}>
            <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
            <XAxis dataKey="name" stroke="#94a3b8" fontSize={12} />
            <YAxis stroke="#94a3b8" fontSize={12} />
            <Tooltip
              contentStyle={{ backgroundColor: '#1e293b', border: '1px solid #10b981' }}
              labelStyle={{ color: '#e2e8f0' }}
            />
            <Line type="monotone" dataKey="throughput" stroke="#10b981" name="QPS" strokeWidth={2} />
          </LineChart>
        </ResponsiveContainer>
      </div>

      <div className="bg-slate-800 rounded-lg p-4">
        <h3 className="text-sm font-medium text-slate-300 mb-3">Statistiques par opérateur</h3>
        <ResponsiveContainer width="100%" height={250}>
          <BarChart data={operatorChartData}>
            <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
            <XAxis dataKey="operator" stroke="#94a3b8" fontSize={12} />
            <YAxis stroke="#94a3b8" fontSize={12} />
            <Tooltip
              contentStyle={{ backgroundColor: '#1e293b', border: '1px solid #8b5cf6' }}
              labelStyle={{ color: '#e2e8f0' }}
            />
            <Legend />
            <Bar dataKey="count" fill="#8b5cf6" name="Nombre d'appels" />
          </BarChart>
        </ResponsiveContainer>
      </div>

      <div className="bg-slate-800 rounded-lg overflow-hidden">
        <table className="w-full text-sm">
          <thead className="bg-slate-700">
            <tr>
              <th className="px-4 py-2 text-left text-slate-300">Requête</th>
              <th className="px-4 py-2 text-left text-slate-300">Latence (ms)</th>
              <th className="px-4 py-2 text-left text-slate-300">Throughput (QPS)</th>
              <th className="px-4 py-2 text-left text-slate-300">P99 (ms)</th>
            </tr>
          </thead>
          <tbody>
            {results.map((r, i) => (
              <tr key={i} className="border-t border-slate-700 hover:bg-slate-700/50 transition-colors">
                <td className="px-4 py-2 font-mono text-slate-400">{r.queryId.slice(0, 8)}</td>
                <td className="px-4 py-2 text-slate-200">{r.avgLatencyMs.toFixed(2)}</td>
                <td className="px-4 py-2 text-slate-200">{r.throughputQps.toFixed(2)}</td>
                <td className="px-4 py-2 text-slate-200">{r.p99LatencyMs.toFixed(2)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};