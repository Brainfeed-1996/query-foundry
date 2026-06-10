// Types pour l'API Query Foundry

export interface QueryRequest {
  sql: string;
  parameters?: Record<string, unknown>;
}

export interface LogicalPlanNode {
  id: string;
  operator: 'Scan' | 'Filter' | 'Project' | 'Aggregate' | 'Sort' | 'Limit' | 'Join';
  condition?: string;
  expressions?: string[];
  groupBy?: string[];
  orderBy?: string[];
  limit?: number;
  joinType?: 'Inner' | 'Left' | 'Right' | 'Full';
  table?: string;
  children?: LogicalPlanNode[];
  estimatedCost?: number;
  estimatedRows?: number;
}

export interface PhysicalPlanNode {
  id: string;
  operator: 'SeqScan' | 'Filter' | 'HashAggregate' | 'SortMerge' | 'Limit' | 'HashJoin';
  condition?: string;
  expressions?: string[];
  table?: string;
  children?: PhysicalPlanNode[];
  actualTimeMs?: number;
  actualRows?: number;
  actualLoops?: number;
}

export interface OperatorStats {
  operator: string;
  count: number;
  totalTimeMs: number;
  avgRows: number;
  minTimeMs: number;
  maxTimeMs: number;
}

export interface BenchmarkResult {
  queryId: string;
  query: string;
  runs: number;
  avgLatencyMs: number;
  minLatencyMs: number;
  maxLatencyMs: number;
  p50LatencyMs: number;
  p95LatencyMs: number;
  p99LatencyMs: number;
  throughputQps: number;
  operatorStats: OperatorStats[];
  timestamp: string;
}