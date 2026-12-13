"""Run the upstream LatentSync CLI with private, shell-safe filenames."""
import sys, subprocess, runpy, os
from pathlib import Path
task, video, audio, steps, scale = sys.argv[1:]
root = Path(task)
os.environ["PATH"] = str(Path(sys.executable).parent) + os.pathsep + os.environ["PATH"]
def convert(src, args, name):
    if not Path(src).is_file():
        raise ValueError("请选择本机素材")
    subprocess.run(["ffmpeg","-nostdin","-v","error","-i",str(Path(src).resolve()),*args,str(root/name)],check=True)
convert(video, ["-an","-r","25","-pix_fmt","yuv420p","-c:v","libx264"],"face.mp4")
convert(audio, ["-vn","-ac","1","-ar","16000"],"voice.wav")
import torch
if not torch.cuda.is_available():
    raise RuntimeError("未检测到可用的 CUDA 显卡")
# The clips above are already 25 fps. Avoid upstream's shared temp directory.
from latentsync.utils import util
read_video = util.read_video
def private_read(path, **kwargs):
    return read_video(path, change_fps=False, use_decord=False)
util.read_video = private_read
from diffusers import AutoencoderKL
original = AutoencoderKL.from_pretrained
AutoencoderKL.from_pretrained = staticmethod(lambda name, **kwargs: original("vae", local_files_only=True, **kwargs))
sys.argv = ["inference", "--unet_config_path","configs/unet/stage2.yaml",
            "--inference_ckpt_path","checkpoints/ls15.pt","--inference_steps",steps,
            "--guidance_scale",scale,"--video_path",task+"/face.mp4","--audio_path",task+"/voice.wav",
            "--video_out_path",task+"/out.mp4","--temp_dir",task+"/render"]
runpy.run_module("scripts.inference",run_name="__main__")
subprocess.run(["ffprobe","-v","error","-show_streams",task+"/out.mp4"],check=True)
