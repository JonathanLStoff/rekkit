import gc
import sys
import time

import numpy as np
import torch
from PIL import Image

from bench import cut_backdrop, key_colour, nearest


def free():
    gc.collect()
    torch.cuda.empty_cache()


def hex_list(palette):
    return ",".join("#%02x%02x%02x" % tuple(c) for c in palette)


class Judge:
    repo = "google/siglip2-base-patch16-224"

    def __init__(self, labels):
        from transformers import AutoModel, AutoProcessor

        self.processor = AutoProcessor.from_pretrained(self.repo)
        model = AutoModel.from_pretrained(self.repo, dtype=torch.float16).to("cuda").eval()
        spare = ["apple", "fish", "boat", "flower", "key", "shield", "bone", "feather", "crown", "bottle",
                 "ladder", "mushroom", "arrow", "book", "lantern", "skull", "leaf", "bread", "bell", "rope"]
        unique = sorted(set(labels))
        self.labels = (unique + spare)[:max(20, len(unique))]
        text = self.processor(text=[f"pixel art of a {t.lower()}" for t in self.labels], padding="max_length",
                              max_length=64, return_tensors="pt").to("cuda")
        with torch.inference_mode():
            self.text = self.features(model.get_text_features(**text))
        self.vision = model.vision_model
        del model
        free()

    @staticmethod
    def features(out):
        out = out if torch.is_tensor(out) else out.pooler_output
        return torch.nn.functional.normalize(out.float(), dim=-1)

    @torch.inference_mode()
    def score(self, original, candidate, label):
        pair = []
        for img in (original, candidate):
            gray = Image.new("RGBA", img.size, (128, 128, 128, 255))
            gray.alpha_composite(img)
            pair.append(nearest(gray.convert("RGB"), 224))
        pixels = self.processor(images=pair, return_tensors="pt").pixel_values.to("cuda", torch.float16)
        image = self.features(self.vision(pixel_values=pixels).pooler_output)
        scores = self.text @ image[1]
        target = self.labels.index(label)
        rank = int((scores > scores[target]).sum()) + 1
        before = self.text @ image[0]
        was = int((before > before[target]).sum()) + 1
        return rank, float(image[0] @ image[1]), was


class Solstice:
    strength = 0.82

    def __init__(self, args, prompts):
        from huggingface_hub import snapshot_download

        folder = snapshot_download("ThalisAI/solstice-62m-pixel-art", revision="1ea68c7d089aac08cbd59ff4acfd68cc40ff0e33",
                                   allow_patterns=["*.py", "*.json", "configs/*", "transformer/*"])
        sys.path.insert(0, folder)
        import generate as g

        self.g = g
        self.palette_lock = args.palette_lock
        device = torch.device("cuda")
        encoder = g.TextEncoder("prism-60m", device)
        unique = sorted(set(prompts))
        condition, self.uncondition = encoder.encode_many(unique)
        self.condition = {p: tuple(c[i:i + 1].clone() for c in condition) for i, p in enumerate(unique)}
        del encoder
        free()
        kind, ext = ("onnx", "fp32.onnx") if args.onnx else ("pytorch", ".safetensors")
        name = f"student-{args.solstice_steps}-step"
        path = f"{kind}/d62-1224/{name}/{ext}" if args.onnx else f"{kind}/d62-1224/{name}{ext}"
        self.backend = g.make_backend(path, device, cuda_graph=not args.onnx)

    def generate(self, jobs):
        condition = tuple(torch.cat(parts) for parts in zip(*(self.condition[j["description"]] for j in jobs)))
        init = torch.cat([self.g.init_from_image(nearest(j["input"], 32)) for j in jobs])
        palette = None
        if self.palette_lock:
            palette = self.g.make_palette(hex_list(np.concatenate([j["palette"] for j in jobs])))
        x = self.g.sample(self.backend, condition, self.uncondition, self.backend.steps, 4.0, jobs[0]["seed"],
                          self.backend.sampler, len(jobs), palette, init, jobs[0]["strength"],
                          seeds=[j["seed"] for j in jobs])
        images = self.g.to_images(x)
        started = time.perf_counter()
        images = [half(image) if j["size"] == 16 else image for j, image in zip(jobs, images)]
        return images, time.perf_counter() - started


def half(image):
    from pixeloe.torch.pixelize import pixelize

    a = np.asarray(image).astype(np.float32) / 255
    rgb = torch.from_numpy(a[..., :3].copy()).permute(2, 0, 1)[None].cuda()
    small = pixelize(rgb, pixel_size=2, thickness=1, mode="contrast", no_post_upscale=True)
    small = (small[0].permute(1, 2, 0).clamp(0, 1).cpu().numpy() * 255).round()
    alpha = (a[..., 3].reshape(16, 2, 16, 2).mean((1, 3)) >= 0.5) * 255
    return Image.fromarray(np.dstack([small, alpha]).astype(np.uint8))


class LoraHooks:
    def __init__(self, model, path, scale):
        from safetensors.torch import load_file

        weights = {k.removeprefix("transformer."): v for k, v in load_file(path).items()}
        hooked = 0
        for name, module in model.named_modules():
            a, b = weights.get(f"{name}.lora_A.weight"), weights.get(f"{name}.lora_B.weight")
            if a is None or b is None:
                continue
            a, b = a.to("cuda", torch.bfloat16), b.to("cuda", torch.bfloat16)
            module.register_forward_hook(
                lambda m, x, y, a=a, b=b: y + scale * ((x[0].to(a.dtype) @ a.T) @ b.T).to(y.dtype))
            hooked += 1
        wanted = len(weights) // 2
        if hooked != wanted:
            raise RuntimeError(f"LoRA matched {hooked} of {wanted} layers of the quantized model")


class Flux:
    strength = 1.0
    vae_repo = "lite-infer/flux.2-klein-4b-nunchaku-lite-int4-r32"
    base = "black-forest-labs/FLUX.2-klein-4B"

    def __init__(self, args, prompts):
        from diffusers import AutoencoderKLFlux2, Flux2Transformer2DModel, GGUFQuantizationConfig
        from huggingface_hub import hf_hub_download
        from xpixel.pipeline_torch import XPixelTorchPipeline
        from xpixel.prompts import load_prompt_cache

        if args.batch != 1:
            raise SystemExit("flux runs at batch 1")
        repo = "rhinoc/xpixel-flux2"
        pipe = XPixelTorchPipeline.__new__(XPixelTorchPipeline)
        pipe.device, pipe.dtype = torch.device("cuda"), torch.bfloat16
        pipe.backbone_mode, pipe.lora_scale, pipe.uncond_cache = "fast4", 1.15, None
        pipe.prompt_cache = load_prompt_cache(hf_hub_download(repo, "prompt_cache_128.pt"))
        pipe.vae = AutoencoderKLFlux2.from_pretrained(self.vae_repo, subfolder="vae", torch_dtype=torch.bfloat16).to("cuda").eval()
        gguf = args.gguf or hf_hub_download("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q5_K_M.gguf")
        pipe.transformer = Flux2Transformer2DModel.from_single_file(
            gguf, config=self.base, subfolder="transformer", torch_dtype=torch.bfloat16,
            quantization_config=GGUFQuantizationConfig(compute_dtype=torch.bfloat16)).to("cuda").eval()
        LoraHooks(pipe.transformer, hf_hub_download(repo, "flux2_pixel_lora_v8_5_1.safetensors"), 1.15)
        self.pipe, self.outline, self.chroma = pipe, args.outline, args.rgb_chroma

    def generate(self, jobs):
        job = jobs[0]
        source = nearest(job["input"], 256)
        if self.chroma:
            key = key_colour(job["palette"])
            backdrop = Image.new("RGBA", source.size, key + (255,))
            backdrop.alpha_composite(source)
            source = backdrop
        image = self.pipe.pixelate(source, target_long=job["size"], outline_mode=self.outline,
                                   transparent="rgb" if self.chroma else "rgba", seed=job["seed"]).image
        started = time.perf_counter()
        if self.chroma:
            image = cut_backdrop(image, key)
        return [image], time.perf_counter() - started


class Sdxl:
    strength = 0.55
    base = "stabilityai/stable-diffusion-xl-base-1.0"

    def __init__(self, args, prompts):
        from diffusers import (AutoencoderKL, AutoencoderTiny, EulerDiscreteScheduler, StableDiffusionXLImg2ImgPipeline,
                               UNet2DConditionModel)
        from huggingface_hub import hf_hub_download
        from safetensors.torch import load_file

        half_precision = dict(torch_dtype=torch.float16, variant="fp16", use_safetensors=True)
        text = StableDiffusionXLImg2ImgPipeline.from_pretrained(self.base, unet=None, vae=None, **half_precision).to("cuda")
        self.embeds = {}
        for prompt in sorted(set(prompts)):
            with torch.inference_mode():
                e, _, p, _ = text.encode_prompt(f"pixel art game texture, {prompt}", device="cuda",
                                                num_images_per_prompt=1, do_classifier_free_guidance=False)
            self.embeds[prompt] = (e.cpu(), p.cpu())
        del text
        free()
        unet = UNet2DConditionModel.from_config(UNet2DConditionModel.load_config(self.base, subfolder="unet"))
        unet = unet.to(torch.float16)
        unet.load_state_dict(load_file(hf_hub_download("ByteDance/SDXL-Lightning", "sdxl_lightning_4step_unet.safetensors")))
        if args.taesd:
            vae = AutoencoderTiny.from_pretrained("madebyollin/taesdxl", torch_dtype=torch.float16)
        else:
            vae = AutoencoderKL.from_pretrained("madebyollin/sdxl-vae-fp16-fix", torch_dtype=torch.float16)
        self.pipe = StableDiffusionXLImg2ImgPipeline.from_pretrained(
            self.base, unet=unet, vae=vae, text_encoder=None, text_encoder_2=None, tokenizer=None, tokenizer_2=None,
            torch_dtype=torch.float16).to("cuda")
        self.pipe.scheduler = EulerDiscreteScheduler.from_config(self.pipe.scheduler.config, timestep_spacing="trailing")
        self.pipe.set_progress_bar_config(disable=True)
        self.convs = [m for net in (unet, vae) for m in net.modules() if isinstance(m, torch.nn.Conv2d)]
        self.thickness = args.thickness

    def generate(self, jobs):
        from pixeloe.torch.pixelize import pixelize

        tiled = jobs[0]["track"] == "B"
        for conv in self.convs:
            conv.padding_mode = "circular" if tiled else "zeros"
        sources, keys = [], []
        for job in jobs:
            key = None if tiled else key_colour(job["palette"])
            source = nearest(job["input"], 512)
            if key:
                backdrop = Image.new("RGBA", source.size, key + (255,))
                backdrop.alpha_composite(source)
                source = backdrop
            keys.append(key)
            sources.append(source.convert("RGB"))
        embeds = [self.embeds[j["description"]] for j in jobs]
        with torch.inference_mode():
            made = self.pipe(
                image=sources, strength=jobs[0]["strength"], num_inference_steps=4, guidance_scale=0.0,
                prompt_embeds=torch.cat([e for e, _ in embeds]).cuda(),
                pooled_prompt_embeds=torch.cat([p for _, p in embeds]).cuda(),
                generator=[torch.Generator("cuda").manual_seed(j["seed"]) for j in jobs], output_type="pt").images
        torch.cuda.synchronize()
        started = time.perf_counter()
        out = []
        for job, key, image in zip(jobs, keys, made):
            thickness = self.thickness if self.thickness is not None else (0 if tiled else 1)
            small = pixelize(image[None].float(), pixel_size=512 // job["size"], thickness=thickness,
                             mode="contrast", no_post_upscale=True)
            small = Image.fromarray((small[0].permute(1, 2, 0).clamp(0, 1).cpu().numpy() * 255).round().astype(np.uint8))
            out.append(cut_backdrop(small, key) if key else small.convert("RGBA"))
        return out, time.perf_counter() - started


RUNNERS = {"solstice": Solstice, "flux": Flux, "sdxl": Sdxl}
