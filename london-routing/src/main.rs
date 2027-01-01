use std::io::{self, Read, Write};
use std::time::Instant;

// 64 bit target. Packed CSR arcs and 1-based binary min-heap, ordered by (cost, node).
fn main() {
    let mut bytes = Vec::with_capacity(8388608);
    io::stdin().read_to_end(&mut bytes).unwrap();
    let input: Vec<usize> = bytes.chunks_exact(8)
        .map(|b|usize::from_le_bytes(b.try_into().unwrap())).collect();
    let (n,m,queries,trace)=(input[0], input[1], input[2], input[3]);
    let first=n+5;
    let pairs=first+m;
    assert_eq!(input.len(),pairs+queries);
    let mut cost=vec![0usize;n];
    let mut prev=vec![0usize;n];
    let mut heap=vec![0usize;m+2];
    let mut records=vec![0usize;queries*4];
    let mut paths=vec![0usize;queries*384+n];
    let mut events=vec![0usize;n*2];
    let mut used=0;
    let mut q=0;
    let begin=Instant::now();
    while q < queries {
        let pair=input[pairs+q];
        let src=pair>>32;
        let dst=pair&4294967295;
        let mut i=0;
        while i<n { cost[i]=4294967295; i+=1; }
        cost[src]=0;
        prev[src]=src;
        let mut size=1;
        heap[1]=src;
        let mut settled=0;
        while size>0 {
            let key=heap[1];
            let tail=heap[size];
            size-=1;
            let mut j=1;
            while j*2<=size {
                let mut c=j*2;
                c+=(c<size && heap[c+1]<heap[c]) as usize;
                if tail<=heap[c] { break; }
                heap[j]=heap[c];
                j=c;
            }
            heap[j]=tail;
            let u=key&4294967295;
            let du=key>>32;
            if cost[u]==du {
                if trace==1 {
                    events[settled*2]=(prev[u]<<32)|u;
                    events[settled*2+1]=begin.elapsed().as_nanos() as usize;
                }
                settled+=1;
                if u==dst {break;}
                let mut e=input[4+u];
                let end=input[5+u];
                while e<end {
                    let edge=input[first+e];
                    let v=edge&4294967295;
                    let dv=du+(edge>>32);
                    if dv<cost[v] {
                        cost[v]=dv;
                        prev[v]=u;
                        let val=(dv<<32)|v;
                        size+=1;
                        let mut k=size;
                        while k>1 && heap[k/2]>val {
                            heap[k]=heap[k/2];
                            k/=2;
                        }
                        heap[k]=val;
                    }
                    e+=1;
                }
            }
        }
        assert_ne!(cost[dst],4294967295);
        let mut node=dst;
        while node!=src {
            paths[used]=node;
            used+=1;
            node=prev[node];
        }
        paths[used]=src;
        used+=1;
        records[q*4]=cost[dst];
        records[q*4+1]=used;
        records[q*4+2]=settled;
        records[q*4+3]=begin.elapsed().as_nanos() as usize;
        q+=1;
    }
    let mut out=Vec::with_capacity((queries*4+used+n*2)*8);
    for v in records.iter().chain(&paths[..used]) {out.extend_from_slice(&v.to_le_bytes());}
    if trace==1 {
        for v in &events[..records[2]*2] {out.extend_from_slice(&v.to_le_bytes());}
    }
    io::stdout().write_all(&out).unwrap();
}
