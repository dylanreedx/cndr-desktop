declare module 'd3-force' {
  // Minimal type declarations for the functions used in graph-layout.ts
  export function forceSimulation<NodeDatum>(nodes?: NodeDatum[]): Simulation<NodeDatum>;
  export function forceLink<NodeDatum, LinkDatum>(links?: LinkDatum[]): ForceLink<NodeDatum, LinkDatum>;
  export function forceManyBody<NodeDatum>(): ForceManyBody<NodeDatum>;
  export function forceCenter<NodeDatum>(x?: number, y?: number): ForceCenter<NodeDatum>;
  export function forceCollide<NodeDatum>(radius?: number | ((d: NodeDatum) => number)): ForceCollide<NodeDatum>;

  export interface Simulation<NodeDatum> {
    force(name: string, force: unknown): this;
    stop(): this;
    tick(iterations?: number): this;
    nodes(): NodeDatum[];
    nodes(nodes: NodeDatum[]): this;
  }

  export interface ForceLink<NodeDatum, LinkDatum> {
    id(fn: (d: NodeDatum) => string): this;
    distance(d: number): this;
    links(): LinkDatum[];
    links(links: LinkDatum[]): this;
    (alpha: number): void;
  }

  export interface ForceManyBody<NodeDatum> {
    strength(s: number): this;
    (alpha: number): void;
  }

  export interface ForceCenter<NodeDatum> {
    (alpha: number): void;
  }

  export interface ForceCollide<NodeDatum> {
    radius(r: number | ((d: NodeDatum) => number)): this;
    (alpha: number): void;
  }
}
