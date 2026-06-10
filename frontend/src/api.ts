import { QueryRequest, LogicalPlanNode, PhysicalPlanNode, BenchmarkResult } from './types';

const API_BASE = '/api';

export async function executeQuery(request: QueryRequest): Promise<LogicalPlanNode> {
  const response = await fetch(`${API_BASE}/query`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) throw new Error('Échec de l\'exécution de la requête');
  return response.json();
}

export async function getLogicalPlan(queryId: string): Promise<LogicalPlanNode> {
  const response = await fetch(`${API_BASE}/plans/logical/${queryId}`);
  if (!response.ok) throw new Error('Plan logique introuvable');
  return response.json();
}

export async function getPhysicalPlan(queryId: string): Promise<PhysicalPlanNode> {
  const response = await fetch(`${API_BASE}/plans/physical/${queryId}`);
  if (!response.ok) throw new Error('Plan physique introuvable');
  return response.json();
}

export async function getBenchmarks(): Promise<BenchmarkResult[]> {
  const response = await fetch(`${API_BASE}/benchmarks`);
  if (!response.ok) throw new Error('Impossible de récupérer les benchmarks');
  return response.json();
}

export async function runBenchmark(sql: string): Promise<BenchmarkResult> {
  const response = await fetch(`${API_BASE}/benchmarks/run`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ sql }),
  });
  if (!response.ok) throw new Error('Échec du benchmark');
  return response.json();
}