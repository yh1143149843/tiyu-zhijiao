import {invoke} from "@tauri-apps/api/core";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

export type Shape = "A"|"B"|"C"|"D"|"E"|"F"|"G"|"H"|"X";
const visemes:Record<Shape,string>={A:"PP",B:"SS",C:"E",D:"aa",E:"O",F:"U",G:"FF",H:"nn",X:"sil"};

export async function loadCoach(){
  const {scene:model}=await new GLTFLoader().parseAsync(await invoke<ArrayBuffer>("avatar_model"),"");
  const scene=new THREE.Scene();
  const camera=new THREE.PerspectiveCamera(29,1,0.01,10);
  camera.position.set(0,1.51,1.28);
  camera.lookAt(0,1.51,0);
  const renderer=new THREE.WebGLRenderer({alpha:true,antialias:true,preserveDrawingBuffer:true});
  renderer.setSize(520,520);
  const light=new THREE.DirectionalLight(0xfff3e6,2.1);
  light.position.set(2,3,4);
  scene.add(model,light,new THREE.HemisphereLight(0xffffff,0xdbeafe,1.65));
  const face:THREE.Mesh[]=[];
  model.traverse(node=>{
    if(node instanceof THREE.Mesh && node.morphTargetDictionary)face.push(node);
  });
  const head=model.getObjectByName("Head");
  const base=head?.quaternion.clone();
  let last=0;
  return {
    draw(ctx:CanvasRenderingContext2D,time:number,shape:Shape){
      const blink=Math.max(0,1-Math.abs((time%3.7)-3.35)/0.1);
      const blend=time<=last?1:1-Math.exp(-30*(time-last));
      last=time;
      for(const mesh of face){
        const weights=mesh.morphTargetInfluences!;
        for(const [name,index] of Object.entries(mesh.morphTargetDictionary!)){
          if(name.startsWith("viseme_")){
            const target=name==="viseme_"+visemes[shape]?0.9:0;
            weights[index]+=(target-weights[index])*blend;
          }else if(name.startsWith("eyeBlink"))weights[index]=blink;
        }
      }
      if(head && base){
        head.quaternion.copy(base);
        head.rotateY(0.045*Math.sin(time*1.6));
        head.rotateX(0.026*Math.sin(time*2.3));
      }
      renderer.render(scene,camera);
      ctx.drawImage(renderer.domElement,436,20,520,520);
    },
    dispose(){
      model.traverse(node=>{
        if(!(node instanceof THREE.Mesh))return;
        node.geometry.dispose();
        for(const material of [node.material].flat()){
          for(const value of Object.values(material))if(value instanceof THREE.Texture)value.dispose();
          material.dispose();
        }
      });
      renderer.dispose();
    }
  };
}
