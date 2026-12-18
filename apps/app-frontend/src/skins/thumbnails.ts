import * as THREE from 'three'
import classicModel from './models/classic-player.glb?url'
import slimModel from './models/slim-player.glb?url'
import { applyCapeTexture, applyTexture, loadTexture } from './materials.ts'
import { cloneSceneForRenderer, disposeScene, loadPlayerModel, releaseGeometry } from './scene.ts'

const width = 272
const height = 340
const images = new Map<string, string>()

/**
 * Renders library cards with one shared WebGL context. Images are cached by texture and arm style,
 * so returning to the page draws nothing again.
 */
export class SkinThumbnails {
	private renderer: THREE.WebGLRenderer | null = null
	private disposed = false

	static cached(texture: string, slim: boolean) {
		return images.get(`${slim}:${texture}`)
	}

	async render(texture: string, slim: boolean) {
		const key = `${slim}:${texture}`
		const cached = images.get(key)
		if (cached) return cached
		const [{ scene: source, animations }, map] = await Promise.all([
			loadPlayerModel(slim ? slimModel : classicModel),
			loadTexture(texture),
		])
		if (this.disposed) {
			map.dispose()
			return null
		}
		const model = cloneSceneForRenderer(source)
		try {
			this.renderer ??= new THREE.WebGLRenderer({
				alpha: true,
				antialias: true,
				preserveDrawingBuffer: true,
			})
			this.renderer.setSize(width, height, false)
			this.renderer.outputColorSpace = THREE.SRGBColorSpace
			this.renderer.toneMapping = THREE.NoToneMapping
			applyTexture(model, map)
			applyCapeTexture(model, null)
			const idle = animations.find((clip) => clip.name === 'idle')
			if (idle) {
				const mixer = new THREE.AnimationMixer(model)
				mixer.clipAction(idle).play()
				mixer.update(0)
			}
			const size = new THREE.Vector3()
			const center = new THREE.Vector3()
			const bounds = new THREE.Box3().setFromObject(model)
			bounds.getSize(size)
			bounds.getCenter(center)
			const group = new THREE.Group()
			model.position.sub(center)
			group.add(model)
			group.rotation.y = Math.PI + Math.PI / 8
			const light = new THREE.DirectionalLight(0xffffff, 1.2)
			light.position.set(-3, 4, -2)
			const root = new THREE.Scene()
			root.add(group, new THREE.AmbientLight(0xffffff, 2), light)
			const camera = new THREE.PerspectiveCamera(25, width / height)
			// Head to knees, like the cards in the design.
			const visible = size.y * 0.86
			const distance = visible / 2 / Math.tan(THREE.MathUtils.degToRad(camera.fov / 2))
			const y = size.y / 2 - visible / 2 + size.y * 0.03
			camera.position.set(0, y, -distance - size.z / 2)
			camera.lookAt(0, y, 0)
			camera.updateProjectionMatrix()
			this.renderer.render(root, camera)
			const image = this.renderer.domElement.toDataURL('image/png')
			if (images.size > 200) images.clear()
			images.set(key, image)
			return image
		} finally {
			disposeScene(model)
			releaseGeometry(model)
			map.dispose()
		}
	}

	dispose() {
		this.disposed = true
		this.renderer?.dispose()
		this.renderer?.forceContextLoss()
		this.renderer = null
	}
}
