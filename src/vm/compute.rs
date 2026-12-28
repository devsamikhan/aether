// ==============================================================================
// AetherCompute & AetherSIMD — Software GPU & Multi-Core Work-Group Engine
// High-Throughput Parallel Compute Shader Kernels across CPU Workgroups
// Pure Rust Standard Library (Zero Third-Party Crates)
// ==============================================================================

use super::value::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Instant;

// ==============================================================================
// 1. Compute Buffer (1D, 2D, 3D Contiguous Memory Layout)
// ==============================================================================

#[derive(Clone, Debug)]
pub struct ComputeBuffer {
    pub dims: [usize; 3], // [X, Y, Z]
    pub data: Vec<f64>,
}

impl ComputeBuffer {
    pub fn new(dims: [usize; 3], data: Vec<f64>) -> Result<Self, String> {
        let expected_len = dims[0] * dims[1] * dims[2];
        if data.len() != expected_len {
            return Err(format!(
                "Buffer size mismatch: expected {} elements for dims {:?}, got {}",
                expected_len,
                dims,
                data.len()
            ));
        }
        Ok(Self { dims, data })
    }

    pub fn zeros(dims: [usize; 3]) -> Self {
        let len = dims[0] * dims[1] * dims[2];
        Self {
            dims,
            data: vec![0.0; len],
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    #[inline(always)]
    pub fn linear_index(&self, x: usize, y: usize, z: usize) -> usize {
        z * (self.dims[0] * self.dims[1]) + y * self.dims[0] + x
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> Option<f64> {
        if x < self.dims[0] && y < self.dims[1] && z < self.dims[2] {
            Some(self.data[self.linear_index(x, y, z)])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, z: usize, val: f64) -> Result<(), String> {
        if x < self.dims[0] && y < self.dims[1] && z < self.dims[2] {
            let idx = self.linear_index(x, y, z);
            self.data[idx] = val;
            Ok(())
        } else {
            Err(format!(
                "Index out of bounds: ({}, {}, {}) for dims {:?}",
                x, y, z, self.dims
            ))
        }
    }
}

// ==============================================================================
// 2. Global Buffer Registry
// ==============================================================================

static COMPUTE_BUFFERS: OnceLock<Mutex<HashMap<u64, Arc<Mutex<ComputeBuffer>>>>> = OnceLock::new();
static NEXT_BUFFER_ID: AtomicU64 = AtomicU64::new(1);

fn get_buffers() -> &'static Mutex<HashMap<u64, Arc<Mutex<ComputeBuffer>>>> {
    COMPUTE_BUFFERS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn register_buffer(buf: ComputeBuffer) -> u64 {
    let id = NEXT_BUFFER_ID.fetch_add(1, Ordering::SeqCst);
    get_buffers()
        .lock()
        .unwrap()
        .insert(id, Arc::new(Mutex::new(buf)));
    id
}

pub fn get_buffer(id: u64) -> Result<Arc<Mutex<ComputeBuffer>>, String> {
    get_buffers()
        .lock()
        .unwrap()
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("ComputeBuffer ID {} not found", id))
}

// ==============================================================================
// 3. Multi-Core WorkGroup Scheduler & Kernel Dispatch
// ==============================================================================

pub struct WorkGroupScheduler;

impl WorkGroupScheduler {
    pub fn worker_count() -> usize {
        thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .max(1)
    }

    /// Dispatches a kernel across a 3D grid with work-groups mapped to CPU worker threads
    #[allow(unused_assignments)]
    pub fn dispatch(
        kernel: &str,
        inputs: &[Arc<Mutex<ComputeBuffer>>],
        output: &Arc<Mutex<ComputeBuffer>>,
        global_size: [usize; 3],
        local_size: [usize; 3],
        push_constants: &[f64],
    ) -> Result<(), String> {
        let gx = global_size[0].max(1);
        let gy = global_size[1].max(1);
        let gz = global_size[2].max(1);

        let lx = local_size[0].max(1);
        let ly = local_size[1].max(1);
        let lz = local_size[2].max(1);

        // Number of workgroups along each dimension
        let num_groups_x = gx.div_ceil(lx);
        let num_groups_y = gy.div_ceil(ly);
        let num_groups_z = gz.div_ceil(lz);
        let total_workgroups = num_groups_x * num_groups_y * num_groups_z;

        if total_workgroups == 0 {
            return Ok(());
        }

        // Check if any input buffer aliases the output buffer
        let aliases_output = inputs.iter().any(|b| Arc::ptr_eq(b, output));

        let in_dims: Vec<[usize; 3]> = inputs.iter().map(|b| b.lock().unwrap().dims).collect();

        // Either snapshot if aliasing output, or take zero-copy read guards
        let in_snapshots: Vec<Vec<f64>>;
        let in_guards: Vec<std::sync::MutexGuard<'_, ComputeBuffer>>;
        let in_slices: Vec<&[f64]>;

        if aliases_output {
            in_snapshots = inputs
                .iter()
                .map(|b| b.lock().unwrap().data.clone())
                .collect();
            in_slices = in_snapshots.iter().map(|v| v.as_slice()).collect();
            in_guards = Vec::new();
        } else {
            in_guards = inputs.iter().map(|b| b.lock().unwrap()).collect();
            in_slices = in_guards.iter().map(|g| g.data.as_slice()).collect();
            in_snapshots = Vec::new();
        }

        // Lock output buffer and get raw slice access
        let mut out_guard = output.lock().unwrap();
        let _out_dims = out_guard.dims;
        let out_data = &mut out_guard.data;

        let num_workers = Self::worker_count().min(total_workgroups);

        // Dispatch based on kernel name
        match kernel {
            "vec_add" => {
                if in_slices.len() < 2 {
                    return Err("vec_add requires 2 input buffers".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let n = gx.min(out_data.len()).min(a.len()).min(b.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        let mut i = 0;
                        let clen = chunk.len();
                        while i + 8 <= clen {
                            let s = start + i;
                            chunk[i] = a[s] + b[s];
                            chunk[i + 1] = a[s + 1] + b[s + 1];
                            chunk[i + 2] = a[s + 2] + b[s + 2];
                            chunk[i + 3] = a[s + 3] + b[s + 3];
                            chunk[i + 4] = a[s + 4] + b[s + 4];
                            chunk[i + 5] = a[s + 5] + b[s + 5];
                            chunk[i + 6] = a[s + 6] + b[s + 6];
                            chunk[i + 7] = a[s + 7] + b[s + 7];
                            i += 8;
                        }
                        while i < clen {
                            chunk[i] = a[start + i] + b[start + i];
                            i += 1;
                        }
                    },
                    out_data,
                );
            }

            "vec_sub" => {
                if in_slices.len() < 2 {
                    return Err("vec_sub requires 2 input buffers".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let n = gx.min(out_data.len()).min(a.len()).min(b.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        let mut i = 0;
                        let clen = chunk.len();
                        while i + 8 <= clen {
                            let s = start + i;
                            chunk[i] = a[s] - b[s];
                            chunk[i + 1] = a[s + 1] - b[s + 1];
                            chunk[i + 2] = a[s + 2] - b[s + 2];
                            chunk[i + 3] = a[s + 3] - b[s + 3];
                            chunk[i + 4] = a[s + 4] - b[s + 4];
                            chunk[i + 5] = a[s + 5] - b[s + 5];
                            chunk[i + 6] = a[s + 6] - b[s + 6];
                            chunk[i + 7] = a[s + 7] - b[s + 7];
                            i += 8;
                        }
                        while i < clen {
                            chunk[i] = a[start + i] - b[start + i];
                            i += 1;
                        }
                    },
                    out_data,
                );
            }

            "vec_mul" => {
                if in_slices.len() < 2 {
                    return Err("vec_mul requires 2 input buffers".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let n = gx.min(out_data.len()).min(a.len()).min(b.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        let mut i = 0;
                        let clen = chunk.len();
                        while i + 8 <= clen {
                            let s = start + i;
                            chunk[i] = a[s] * b[s];
                            chunk[i + 1] = a[s + 1] * b[s + 1];
                            chunk[i + 2] = a[s + 2] * b[s + 2];
                            chunk[i + 3] = a[s + 3] * b[s + 3];
                            chunk[i + 4] = a[s + 4] * b[s + 4];
                            chunk[i + 5] = a[s + 5] * b[s + 5];
                            chunk[i + 6] = a[s + 6] * b[s + 6];
                            chunk[i + 7] = a[s + 7] * b[s + 7];
                            i += 8;
                        }
                        while i < clen {
                            chunk[i] = a[start + i] * b[start + i];
                            i += 1;
                        }
                    },
                    out_data,
                );
            }

            "vec_div" => {
                if in_slices.len() < 2 {
                    return Err("vec_div requires 2 input buffers".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let n = gx.min(out_data.len()).min(a.len()).min(b.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        for (local_idx, i) in (start.._end).enumerate() {
                            chunk[local_idx] = if b[i] == 0.0 { 0.0 } else { a[i] / b[i] };
                        }
                    },
                    out_data,
                );
            }

            "fma" => {
                // Fused Multiply-Add: out[i] = a[i] * b[i] + c[i]
                if in_slices.len() < 3 {
                    return Err("fma requires 3 input buffers (a, b, c)".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let c = in_slices[2];
                let n = gx
                    .min(out_data.len())
                    .min(a.len())
                    .min(b.len())
                    .min(c.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        let mut i = 0;
                        let clen = chunk.len();
                        while i + 8 <= clen {
                            let s = start + i;
                            chunk[i] = a[s].mul_add(b[s], c[s]);
                            chunk[i + 1] = a[s + 1].mul_add(b[s + 1], c[s + 1]);
                            chunk[i + 2] = a[s + 2].mul_add(b[s + 2], c[s + 2]);
                            chunk[i + 3] = a[s + 3].mul_add(b[s + 3], c[s + 3]);
                            chunk[i + 4] = a[s + 4].mul_add(b[s + 4], c[s + 4]);
                            chunk[i + 5] = a[s + 5].mul_add(b[s + 5], c[s + 5]);
                            chunk[i + 6] = a[s + 6].mul_add(b[s + 6], c[s + 6]);
                            chunk[i + 7] = a[s + 7].mul_add(b[s + 7], c[s + 7]);
                            i += 8;
                        }
                        while i < clen {
                            chunk[i] = a[start + i].mul_add(b[start + i], c[start + i]);
                            i += 1;
                        }
                    },
                    out_data,
                );
            }

            "scale_bias" => {
                if in_slices.is_empty() {
                    return Err("scale_bias requires 1 input buffer".into());
                }
                let scale = push_constants.first().copied().unwrap_or(1.0);
                let bias = push_constants.get(1).copied().unwrap_or(0.0);
                let a = in_slices[0];
                let n = gx.min(out_data.len()).min(a.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        let mut i = 0;
                        let clen = chunk.len();
                        while i + 8 <= clen {
                            let s = start + i;
                            chunk[i] = a[s].mul_add(scale, bias);
                            chunk[i + 1] = a[s + 1].mul_add(scale, bias);
                            chunk[i + 2] = a[s + 2].mul_add(scale, bias);
                            chunk[i + 3] = a[s + 3].mul_add(scale, bias);
                            chunk[i + 4] = a[s + 4].mul_add(scale, bias);
                            chunk[i + 5] = a[s + 5].mul_add(scale, bias);
                            chunk[i + 6] = a[s + 6].mul_add(scale, bias);
                            chunk[i + 7] = a[s + 7].mul_add(scale, bias);
                            i += 8;
                        }
                        while i < clen {
                            chunk[i] = a[start + i].mul_add(scale, bias);
                            i += 1;
                        }
                    },
                    out_data,
                );
            }

            "clamp" => {
                if in_slices.is_empty() {
                    return Err("clamp requires 1 input buffer".into());
                }
                let min_val = push_constants.first().copied().unwrap_or(0.0);
                let max_val = push_constants.get(1).copied().unwrap_or(1.0);
                let a = in_slices[0];
                let n = gx.min(out_data.len()).min(a.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        for (local_idx, i) in (start.._end).enumerate() {
                            chunk[local_idx] = a[i].clamp(min_val, max_val);
                        }
                    },
                    out_data,
                );
            }

            "relu" => {
                if in_slices.is_empty() {
                    return Err("relu requires 1 input buffer".into());
                }
                let a = in_slices[0];
                let n = gx.min(out_data.len()).min(a.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        for (local_idx, i) in (start.._end).enumerate() {
                            chunk[local_idx] = if a[i] > 0.0 { a[i] } else { 0.0 };
                        }
                    },
                    out_data,
                );
            }

            "sigmoid" => {
                if in_slices.is_empty() {
                    return Err("sigmoid requires 1 input buffer".into());
                }
                let a = in_slices[0];
                let n = gx.min(out_data.len()).min(a.len());

                Self::parallel_chunked(
                    n,
                    num_workers,
                    |start, _end, chunk| {
                        for (local_idx, i) in (start.._end).enumerate() {
                            chunk[local_idx] = 1.0 / (1.0 + (-a[i]).exp());
                        }
                    },
                    out_data,
                );
            }

            "matmul" => {
                // A: [M, K], B: [K, N], Out: [M, N]
                if in_slices.len() < 2 {
                    return Err("matmul requires 2 input buffers (A, B)".into());
                }
                let m = in_dims[0][1].max(1);
                let k = in_dims[0][0].max(1);
                let n = in_dims[1][0].max(1);

                if in_dims[1][1] != k {
                    return Err(format!(
                        "matmul dimension mismatch: A is [{}x{}], B is [{}x{}]",
                        m, k, in_dims[1][1], n
                    ));
                }

                let a = in_slices[0];
                let b = in_slices[1];

                // Parallelize over rows M across CPU workers
                thread::scope(|s| {
                    let chunk_size = m.div_ceil(num_workers);
                    let out_chunks = out_data.chunks_mut(chunk_size * n);

                    for (worker_idx, chunk) in out_chunks.enumerate() {
                        s.spawn(move || {
                            let row_start = worker_idx * chunk_size;
                            let row_end = (row_start + chunk.len() / n).min(m);

                            for r in row_start..row_end {
                                let local_r = r - row_start;
                                for c in 0..n {
                                    let mut sum = 0.0;
                                    for p in 0..k {
                                        sum += a[r * k + p] * b[p * n + c];
                                    }
                                    chunk[local_r * n + c] = sum;
                                }
                            }
                        });
                    }
                });
            }

            "conv2d" => {
                // Input 0: Image [W, H, 1], Input 1: Kernel [KW, KH, 1]
                if in_slices.len() < 2 {
                    return Err("conv2d requires image buffer and kernel buffer".into());
                }
                let img_w = in_dims[0][0];
                let img_h = in_dims[0][1];
                let kern_w = in_dims[1][0];
                let kern_h = in_dims[1][1];

                if kern_w.is_multiple_of(2) || kern_h.is_multiple_of(2) {
                    return Err("conv2d kernel dimensions must be odd (e.g. 3x3, 5x5)".into());
                }

                let pad_x = (kern_w / 2) as isize;
                let pad_y = (kern_h / 2) as isize;
                let img = in_slices[0];
                let kernel_weights = in_slices[1];

                // Parallelize rows of the 2D image across CPU workers
                thread::scope(|s| {
                    let chunk_size = img_h.div_ceil(num_workers);
                    let out_chunks = out_data.chunks_mut(chunk_size * img_w);

                    for (worker_idx, chunk) in out_chunks.enumerate() {
                        s.spawn(move || {
                            let y_start = worker_idx * chunk_size;
                            let y_end = (y_start + chunk.len() / img_w).min(img_h);

                            for y in y_start..y_end {
                                let local_y = y - y_start;
                                for x in 0..img_w {
                                    let mut acc = 0.0;
                                    for ky in 0..kern_h {
                                        for kx in 0..kern_w {
                                            let src_x = x as isize + kx as isize - pad_x;
                                            let src_y = y as isize + ky as isize - pad_y;

                                            if src_x >= 0
                                                && src_x < img_w as isize
                                                && src_y >= 0
                                                && src_y < img_h as isize
                                            {
                                                let pixel = img
                                                    [(src_y as usize) * img_w + (src_x as usize)];
                                                let weight = kernel_weights[ky * kern_w + kx];
                                                acc += pixel * weight;
                                            }
                                        }
                                    }
                                    chunk[local_y * img_w + x] = acc;
                                }
                            }
                        });
                    }
                });
            }

            "parallel_sum" => {
                if in_slices.is_empty() {
                    return Err("parallel_sum requires 1 input buffer".into());
                }
                let a = in_slices[0];
                let n = a.len();
                let chunk_size = n.div_ceil(num_workers);

                let partial_sums: Vec<f64> = thread::scope(|s| {
                    let mut handles = Vec::new();
                    for chunk in a.chunks(chunk_size) {
                        handles.push(s.spawn(move || {
                            let mut acc0 = 0.0;
                            let mut acc1 = 0.0;
                            let mut acc2 = 0.0;
                            let mut acc3 = 0.0;
                            let mut i = 0;
                            let clen = chunk.len();
                            while i + 4 <= clen {
                                acc0 += chunk[i];
                                acc1 += chunk[i + 1];
                                acc2 += chunk[i + 2];
                                acc3 += chunk[i + 3];
                                i += 4;
                            }
                            while i < clen {
                                acc0 += chunk[i];
                                i += 1;
                            }
                            (acc0 + acc1) + (acc2 + acc3)
                        }));
                    }
                    handles.into_iter().map(|h| h.join().unwrap()).collect()
                });

                let total: f64 = partial_sums.iter().sum();
                if !out_data.is_empty() {
                    out_data[0] = total;
                }
            }

            "parallel_max" => {
                if in_slices.is_empty() {
                    return Err("parallel_max requires 1 input buffer".into());
                }
                let a = in_slices[0];
                let n = a.len();
                let chunk_size = n.div_ceil(num_workers);

                let partial_maxs: Vec<f64> = thread::scope(|s| {
                    let mut handles = Vec::new();
                    for chunk in a.chunks(chunk_size) {
                        handles.push(s.spawn(move || {
                            chunk.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                        }));
                    }
                    handles.into_iter().map(|h| h.join().unwrap()).collect()
                });

                let maximum = partial_maxs
                    .iter()
                    .cloned()
                    .fold(f64::NEG_INFINITY, f64::max);
                if !out_data.is_empty() {
                    out_data[0] = maximum;
                }
            }

            "dot_product" => {
                if in_slices.len() < 2 {
                    return Err("dot_product requires 2 input buffers".into());
                }
                let a = in_slices[0];
                let b = in_slices[1];
                let n = a.len().min(b.len());
                let chunk_size = n.div_ceil(num_workers);

                let partial_dots: Vec<f64> = thread::scope(|s| {
                    let mut handles = Vec::new();
                    let a_chunks = a[..n].chunks(chunk_size);
                    let b_chunks = b[..n].chunks(chunk_size);

                    for (ac, bc) in a_chunks.zip(b_chunks) {
                        handles.push(s.spawn(move || {
                            let mut acc0 = 0.0;
                            let mut acc1 = 0.0;
                            let mut i = 0;
                            let clen = ac.len();
                            while i + 2 <= clen {
                                acc0 += ac[i] * bc[i];
                                acc1 += ac[i + 1] * bc[i + 1];
                                i += 2;
                            }
                            while i < clen {
                                acc0 += ac[i] * bc[i];
                                i += 1;
                            }
                            acc0 + acc1
                        }));
                    }
                    handles.into_iter().map(|h| h.join().unwrap()).collect()
                });

                let total: f64 = partial_dots.iter().sum();
                if !out_data.is_empty() {
                    out_data[0] = total;
                }
            }

            custom => {
                return Err(format!("Unknown compute shader kernel '{}'", custom));
            }
        }

        Ok(())
    }

    /// Parallel chunk helper partitioning contiguous slices across worker threads
    fn parallel_chunked<F>(
        total_len: usize,
        num_workers: usize,
        kernel_fn: F,
        out_slice: &mut [f64],
    ) where
        F: Fn(usize, usize, &mut [f64]) + Send + Sync,
    {
        if total_len == 0 {
            return;
        }
        if total_len < 32768 || num_workers <= 1 {
            kernel_fn(0, total_len, &mut out_slice[..total_len]);
            return;
        }
        let chunk_size = total_len.div_ceil(num_workers);

        thread::scope(|s| {
            for (worker_idx, chunk) in out_slice[..total_len].chunks_mut(chunk_size).enumerate() {
                let k_fn = &kernel_fn;
                let global_start = worker_idx * chunk_size;
                s.spawn(move || {
                    let len = chunk.len();
                    k_fn(global_start, global_start + len, chunk);
                });
            }
        });
    }
}

// ==============================================================================
// 4. Native VM Module Bindings
// ==============================================================================

pub fn register_compute_module(globals: &mut HashMap<String, Value>) {
    let mut mod_map = HashMap::new();

    // 1. Compute.hardware_info() -> map
    mod_map.insert(
        "hardware_info".to_string(),
        Value::Native("Compute.hardware_info".into(), |_| {
            let mut info = HashMap::new();
            info.insert(
                "device_type".to_string(),
                Value::string("Aether Software GPU / SIMD Work-Group Engine"),
            );
            info.insert(
                "cpu_cores".to_string(),
                Value::Int(WorkGroupScheduler::worker_count() as i64),
            );
            info.insert("max_workgroup_size".to_string(), Value::Int(1024));
            info.insert("subgroup_simd_width".to_string(), Value::Int(64));
            info.insert("memory_unified".to_string(), Value::Bool(true));
            Ok(Value::map(info))
        }),
    );

    // 2. Compute.create_buffer(dims, initial_data?) -> buffer_id
    mod_map.insert(
        "create_buffer".to_string(),
        Value::Native("Compute.create_buffer".into(), |args| {
            if args.is_empty() {
                return Err(
                    "Compute.create_buffer(dims, initial_data?) requires dims array".into(),
                );
            }

            let dims = parse_dims(&args[0])?;
            let initial = if args.len() > 1 && args[1] != Value::Nil {
                match &args[1] {
                    Value::Array(arr) => arr
                        .lock()
                        .iter()
                        .map(|v| match v {
                            Value::Float(f) => *f,
                            Value::Int(i) => *i as f64,
                            _ => 0.0,
                        })
                        .collect(),
                    _ => return Err("initial_data must be an array of numbers".into()),
                }
            } else {
                vec![0.0; dims[0] * dims[1] * dims[2]]
            };

            let buf = ComputeBuffer::new(dims, initial)?;
            let id = register_buffer(buf);
            Ok(Value::Int(id as i64))
        }),
    );

    // 3. Compute.buffer_to_array(buffer_id) -> array
    mod_map.insert(
        "buffer_to_array".to_string(),
        Value::Native("Compute.buffer_to_array".into(), |args| {
            if args.is_empty() {
                return Err("Compute.buffer_to_array(buffer_id) requires buffer_id".into());
            }
            let id = match args[0] {
                Value::Int(i) => i as u64,
                _ => return Err("buffer_id must be integer".into()),
            };

            let buf_arc = get_buffer(id)?;
            let buf = buf_arc.lock().unwrap();
            let vals: Vec<Value> = buf.data.iter().map(|&f| Value::Float(f)).collect();
            Ok(Value::array(vals))
        }),
    );

    // 4. Compute.buffer_shape(buffer_id) -> [x, y, z]
    mod_map.insert(
        "buffer_shape".to_string(),
        Value::Native("Compute.buffer_shape".into(), |args| {
            if args.is_empty() {
                return Err("Compute.buffer_shape(buffer_id) requires buffer_id".into());
            }
            let id = match args[0] {
                Value::Int(i) => i as u64,
                _ => return Err("buffer_id must be integer".into()),
            };

            let buf_arc = get_buffer(id)?;
            let buf = buf_arc.lock().unwrap();
            Ok(Value::array(vec![
                Value::Int(buf.dims[0] as i64),
                Value::Int(buf.dims[1] as i64),
                Value::Int(buf.dims[2] as i64),
            ]))
        }),
    );

    // 5. Compute.dispatch(kernel, inputs, output, global_size, local_size, push_constants?)
    mod_map.insert(
        "dispatch".to_string(),
        Value::Native("Compute.dispatch".into(), compute_dispatch_internal),
    );

    // 6. Compute.benchmark(kernel, inputs, output, global_size, local_size, iterations?) -> map
    mod_map.insert(
        "benchmark".to_string(),
        Value::Native("Compute.benchmark".into(), |args| {
            if args.len() < 5 {
                return Err("Compute.benchmark(kernel, inputs, output, global_size, local_size, iterations?) requires at least 5 arguments".into());
            }

            let iterations = if args.len() > 6 {
                match args[6] {
                    Value::Int(i) if i > 0 => i as usize,
                    _ => 10,
                }
            } else {
                10
            };

            let start = Instant::now();
            for _ in 0..iterations {
                let _ = compute_dispatch_internal(args)?;
            }
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let avg_ms = elapsed_ms / iterations as f64;

            let mut stats = HashMap::new();
            stats.insert("kernel".to_string(), args[0].clone());
            stats.insert("iterations".to_string(), Value::Int(iterations as i64));
            stats.insert("total_ms".to_string(), Value::Float(elapsed_ms));
            stats.insert("avg_ms".to_string(), Value::Float(avg_ms));
            stats.insert("cores_used".to_string(), Value::Int(WorkGroupScheduler::worker_count() as i64));
            Ok(Value::map(stats))
        }),
    );

    // 7. Compute.dot_product(a, b) -> float
    // Additive convenience alias documented in the README: accepts two
    // numeric arrays (e.g. Compute.dot_product([1.0, 2.0], [3.0, 4.0]))
    // or two compute-buffer IDs, in which case it runs the existing
    // "dot_product" dispatch kernel. Compute.dispatch is unchanged.
    mod_map.insert(
        "dot_product".to_string(),
        Value::Native("Compute.dot_product".into(), compute_dot_product_internal),
    );

    globals.insert("Compute".to_string(), Value::map(mod_map.clone()));
    globals.insert("__native_compute".to_string(), Value::map(mod_map));
}

fn extract_numeric_array(val: &Value, arg_name: &str) -> Result<Vec<f64>, String> {
    match val {
        Value::Array(arr) => arr
            .lock()
            .iter()
            .map(|v| match v {
                Value::Float(f) => Ok(*f),
                Value::Int(i) => Ok(*i as f64),
                other => Err(format!(
                    "Compute.dot_product {} must contain only numbers, got {}",
                    arg_name,
                    other.type_name()
                )),
            })
            .collect(),
        other => Err(format!(
            "Compute.dot_product {} must be an array of numbers or a buffer ID, got {}",
            arg_name,
            other.type_name()
        )),
    }
}

fn compute_dot_product_internal(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err("Compute.dot_product(a, b) requires exactly 2 arguments".into());
    }

    // Buffer-ID form: reuse the existing dispatch kernel unchanged.
    if let (Value::Int(a_id), Value::Int(b_id)) = (&args[0], &args[1]) {
        let a_buf = get_buffer(*a_id as u64)?;
        let b_buf = get_buffer(*b_id as u64)?;
        let n = {
            let a_len = a_buf.lock().unwrap().data.len();
            let b_len = b_buf.lock().unwrap().data.len();
            if a_len != b_len {
                return Err(format!(
                    "Compute.dot_product requires equal-length inputs, got {} and {}",
                    a_len, b_len
                ));
            }
            a_len
        };
        let out_id = register_buffer(ComputeBuffer::zeros([1, 1, 1]));
        let out_buf = get_buffer(out_id)?;
        WorkGroupScheduler::dispatch(
            "dot_product",
            &[a_buf, b_buf],
            &out_buf,
            [n.max(1), 1, 1],
            [64, 1, 1],
            &[],
        )?;
        let total = out_buf.lock().unwrap().data.first().copied().unwrap_or(0.0);
        return Ok(Value::Float(total));
    }

    // Array form, as documented in the README.
    let a = extract_numeric_array(&args[0], "first argument")?;
    let b = extract_numeric_array(&args[1], "second argument")?;
    if a.len() != b.len() {
        return Err(format!(
            "Compute.dot_product requires equal-length inputs, got {} and {}",
            a.len(),
            b.len()
        ));
    }
    let total: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    Ok(Value::Float(total))
}

fn compute_dispatch_internal(args: &[Value]) -> Result<Value, String> {
    if args.len() < 5 {
        return Err("Compute.dispatch(kernel, inputs, output, global_size, local_size, push_constants?) requires at least 5 arguments".into());
    }

    let kernel = args[0].to_string();

    let input_ids: Vec<u64> = match &args[1] {
        Value::Array(arr) => arr
            .lock()
            .iter()
            .map(|v| match v {
                Value::Int(i) => *i as u64,
                _ => 0,
            })
            .collect(),
        Value::Int(i) => vec![*i as u64],
        _ => return Err("inputs must be array of buffer IDs or single buffer ID".into()),
    };

    let output_id = match args[2] {
        Value::Int(i) => i as u64,
        _ => return Err("output must be buffer ID integer".into()),
    };

    let global_size = parse_dims(&args[3])?;
    let local_size = parse_dims(&args[4])?;

    let push_constants: Vec<f64> = if args.len() > 5 && args[5] != Value::Nil {
        match &args[5] {
            Value::Array(arr) => arr
                .lock()
                .iter()
                .map(|v| match v {
                    Value::Float(f) => *f,
                    Value::Int(i) => *i as f64,
                    _ => 0.0,
                })
                .collect(),
            Value::Float(f) => vec![*f],
            Value::Int(i) => vec![*i as f64],
            _ => Vec::new(),
        }
    } else {
        Vec::new()
    };

    let mut input_buffers = Vec::new();
    for id in input_ids {
        input_buffers.push(get_buffer(id)?);
    }

    let output_buf = get_buffer(output_id)?;

    WorkGroupScheduler::dispatch(
        &kernel,
        &input_buffers,
        &output_buf,
        global_size,
        local_size,
        &push_constants,
    )?;

    Ok(Value::Int(output_id as i64))
}

fn parse_dims(val: &Value) -> Result<[usize; 3], String> {
    match val {
        Value::Array(arr) => {
            let items = arr.lock();
            let x = items
                .first()
                .and_then(|v| match v {
                    Value::Int(i) => Some(*i as usize),
                    _ => None,
                })
                .unwrap_or(1);
            let y = items
                .get(1)
                .and_then(|v| match v {
                    Value::Int(i) => Some(*i as usize),
                    _ => None,
                })
                .unwrap_or(1);
            let z = items
                .get(2)
                .and_then(|v| match v {
                    Value::Int(i) => Some(*i as usize),
                    _ => None,
                })
                .unwrap_or(1);
            Ok([x.max(1), y.max(1), z.max(1)])
        }
        Value::Int(i) => Ok([(*i as usize).max(1), 1, 1]),
        _ => Err("Dimensions must be an array [x, y, z] or single integer".into()),
    }
}
