//! Axis-aligned voxel collision primitives, independent of rendering and input.
use crate::voxel::{BlockPos, VoxelWorld, AIR};
const EPS:f32=1e-5;
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Aabb{pub center:[f32;3],pub half_extents:[f32;3]}
impl Aabb{
 pub fn new(center:[f32;3],half_extents:[f32;3])->Self{assert!(center.iter().all(|v|v.is_finite()));assert!(half_extents.iter().all(|v|v.is_finite()&&*v>0.0));Self{center,half_extents}}
 pub fn min(&self)->[f32;3]{core::array::from_fn(|i|self.center[i]-self.half_extents[i])}
 pub fn max(&self)->[f32;3]{core::array::from_fn(|i|self.center[i]+self.half_extents[i])}
}
#[derive(Debug,Default,Clone,Copy,PartialEq,Eq)]
pub struct CollisionFlags{pub west:bool,pub east:bool,pub down:bool,pub up:bool,pub north:bool,pub south:bool}
impl CollisionFlags{pub fn grounded(self)->bool{self.down}pub fn horizontal(self)->bool{self.west||self.east||self.north||self.south}}

/// Swept axis-separated movement; empty/missing chunks are non-solid.
pub fn move_and_collide(world:&VoxelWorld,body:&mut Aabb,displacement:[f32;3])->CollisionFlags{
 let mut flags=CollisionFlags::default();
 for axis in 0..3{let d=displacement[axis];if !d.is_finite()||d.abs()<=EPS{continue}
 let allowed=sweep_axis(world,body,axis,d);body.center[axis]+=allowed;
 if allowed.abs()+EPS<d.abs(){match(axis,d.is_sign_positive()){
 (0,false)=>flags.west=true,(0,true)=>flags.east=true,(1,false)=>flags.down=true,(1,true)=>flags.up=true,(2,false)=>flags.north=true,(2,true)=>flags.south=true,_=>unreachable!()}}
 }flags
}
fn sweep_axis(world:&VoxelWorld,body:&Aabb,axis:usize,d:f32)->f32{
 let min=body.min();let max=body.max();let edge=if d>0.0{max[axis]+d}else{min[axis]+d};
 let mut ranges=[min[0].floor() as i32..=max[0].floor() as i32,min[1].floor() as i32..=max[1].floor() as i32,min[2].floor() as i32..=max[2].floor() as i32];
 ranges[axis]=min[axis].min(edge).floor() as i32..=max[axis].max(edge).floor() as i32;
 let mut allowed=d;
 for x in ranges[0].clone(){for y in ranges[1].clone(){for z in ranges[2].clone(){
 if world.get_block(BlockPos::new(x,y,z))==AIR{continue}
 let lo=[x as f32,y as f32,z as f32];let hi=[lo[0]+1.0,lo[1]+1.0,lo[2]+1.0];
 if !(0..3).filter(|&i|i!=axis).all(|i|max[i]>lo[i]+EPS&&min[i]<hi[i]-EPS){continue}
 if d>0.0{if lo[axis]>=max[axis]-EPS&&lo[axis]<=max[axis]+d+EPS{allowed=allowed.min((lo[axis]-max[axis]).max(0.0));}}
 else if hi[axis]<=min[axis]+EPS&&hi[axis]>=min[axis]+d-EPS{allowed=allowed.max((hi[axis]-min[axis]).min(0.0));}
 }}}
 allowed
}


/// Minimal fixed-step-friendly player body. Input supplies horizontal velocity
/// and a one-frame jump edge; this type owns gravity and vertical collision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KinematicBody {
    pub bounds: Aabb,
    pub velocity: [f32; 3],
    pub grounded: bool,
}

impl KinematicBody {
    pub fn new(bounds: Aabb) -> Self {
        Self { bounds, velocity: [0.0; 3], grounded: false }
    }

    /// Advance one simulation step. `horizontal_velocity` is world-space X/Z
    /// velocity in blocks per second; `dt` is clamped to avoid giant catch-up
    /// steps after an app pause. Returns collision flags for the step.
    pub fn step(
        &mut self,
        world: &VoxelWorld,
        horizontal_velocity: [f32; 2],
        jump_pressed: bool,
        dt: f32,
        gravity: f32,
        jump_speed: f32,
    ) -> CollisionFlags {
        if !dt.is_finite() || dt <= 0.0 { return CollisionFlags::default(); }
        let dt = dt.min(0.05);
        self.velocity[0] = if horizontal_velocity[0].is_finite() { horizontal_velocity[0] } else { 0.0 };
        self.velocity[2] = if horizontal_velocity[1].is_finite() { horizontal_velocity[1] } else { 0.0 };
        if jump_pressed && self.grounded && jump_speed.is_finite() && jump_speed > 0.0 {
            self.velocity[1] = jump_speed;
            self.grounded = false;
        }
        if gravity.is_finite() && gravity > 0.0 {
            self.velocity[1] -= gravity * dt;
        }
        let flags = move_and_collide(world, &mut self.bounds, [
            self.velocity[0] * dt,
            self.velocity[1] * dt,
            self.velocity[2] * dt,
        ]);
        if flags.down { self.velocity[1] = 0.0; self.grounded = true; }
        else if flags.up { self.velocity[1] = 0.0; self.grounded = false; }
        else { self.grounded = false; }
        if flags.west || flags.east { self.velocity[0] = 0.0; }
        if flags.north || flags.south { self.velocity[2] = 0.0; }
        flags
    }
}
\n#[cfg(test)]mod tests{
 use super::*;use crate::voxel::{DIRT,STONE};
 fn wall()->VoxelWorld{let mut w=VoxelWorld::default();for y in 0..4{for z in -2..=2{w.set_block(BlockPos::new(2,y,z),STONE);}}w}
 #[test]fn positive_wall(){let w=wall();let mut b=Aabb::new([0.5,1.0,0.5],[0.3,0.4,0.3]);let f=move_and_collide(&w,&mut b,[5.0,0.0,0.0]);assert!(f.east);assert!((b.max()[0]-2.0).abs()<1e-4);}
 #[test]fn negative_wall(){let mut w=VoxelWorld::default();w.set_block(BlockPos::new(-2,0,0),STONE);let mut b=Aabb::new([0.5,0.5,0.5],[0.25;3]);let f=move_and_collide(&w,&mut b,[-5.0,0.0,0.0]);assert!(f.west);assert!((b.min()[0]+1.0).abs()<1e-4);}
 #[test]fn floor_sets_grounded(){let mut w=VoxelWorld::default();for x in -1..=1{for z in -1..=1{w.set_block(BlockPos::new(x,0,z),DIRT);}}let mut b=Aabb::new([0.5,3.0,0.5],[0.3,0.9,0.3]);let f=move_and_collide(&w,&mut b,[0.0,-5.0,0.0]);assert!(f.grounded());assert!((b.min()[1]-1.0).abs()<1e-4);}
 #[test]fn ceiling_stops_upward_motion(){let mut w=VoxelWorld::default();w.set_block(BlockPos::new(0,3,0),STONE);let mut b=Aabb::new([0.5,1.5,0.5],[0.3,0.5,0.3]);let f=move_and_collide(&w,&mut b,[0.0,5.0,0.0]);assert!(f.up);assert!((b.max()[1]-3.0).abs()<1e-4);}
 #[test]fn diagonal_slides(){let w=wall();let mut b=Aabb::new([0.5,1.0,-1.5],[0.3,0.4,0.3]);let f=move_and_collide(&w,&mut b,[5.0,0.0,2.0]);assert!(f.east);assert!((b.center[2]-0.5).abs()<1e-4);}
 #[test]fn large_delta_does_not_tunnel(){let w=wall();let mut b=Aabb::new([-10.0,1.0,0.5],[0.2,0.4,0.2]);let f=move_and_collide(&w,&mut b,[30.0,0.0,0.0]);assert!(f.east);assert!((b.max()[0]-2.0).abs()<1e-4);}
 #[test]fn air_allows_motion(){let w=VoxelWorld::default();let mut b=Aabb::new([0.0;3],[0.4,0.9,0.4]);let f=move_and_collide(&w,&mut b,[1.0,2.0,-3.0]);assert_eq!(f,CollisionFlags::default());assert_eq!(b.center,[1.0,2.0,-3.0]);}
 #[test]fn jump_requires_ground_and_applies_gravity(){
  let mut w=VoxelWorld::default();for x in -1..=1{for z in -1..=1{w.set_block(BlockPos::new(x,0,z),DIRT);}}
  let mut p=KinematicBody::new(Aabb::new([0.5,1.9,0.5],[0.3,0.9,0.3]));p.grounded=true;
  p.step(&w,[0.0,0.0],true,1.0/60.0,18.0,7.0);assert!(p.velocity[1]>0.0);assert!(p.bounds.center[1]>1.9);
  let v=p.velocity[1];p.grounded=false;p.step(&w,[0.0,0.0],true,1.0/60.0,18.0,7.0);assert!(p.velocity[1]<v);
 }
 #[test]fn kinematic_body_lands_and_resets_vertical_speed(){
  let mut w=VoxelWorld::default();for x in -1..=1{for z in -1..=1{w.set_block(BlockPos::new(x,0,z),DIRT);}}
  let mut p=KinematicBody::new(Aabb::new([0.5,3.0,0.5],[0.3,0.9,0.3]));p.velocity[1]=-30.0;
  let flags=p.step(&w,[0.0,0.0],false,0.05,18.0,7.0);
  assert!(flags.down);assert!(p.grounded);assert_eq!(p.velocity[1],0.0);assert!((p.bounds.min()[1]-1.0).abs()<1e-4);
 }

}
