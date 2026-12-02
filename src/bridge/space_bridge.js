import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import Lenis from 'lenis';

function initThreeSpace() {
  const canvas = document.getElementById('three-space-canvas');
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  if (!canvas || prefersReducedMotion) return;

  // 1. Scene & Perspective Camera Setup
  const scene = new THREE.Scene();
  scene.fog = new THREE.FogExp2(0xcce6f6, 0.0016);

  const camera = new THREE.PerspectiveCamera(45, window.innerWidth / window.innerHeight, 0.1, 1000);
  camera.position.set(0, 0, 9.4);

  // 2. High-Performance WebGL Renderer
  const renderer = new THREE.WebGLRenderer({
    canvas,
    alpha: true,
    antialias: true,
    powerPreference: 'high-performance'
  });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setSize(window.innerWidth, window.innerHeight);
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.25;

  // 3. Directional Key & Specular Lighting
  const keyLight = new THREE.DirectionalLight(0xffffff, 4.0);
  keyLight.position.set(12, 16, 14);
  scene.add(keyLight);

  const fillLight = new THREE.DirectionalLight(0xbae6fd, 2.6);
  fillLight.position.set(-8, -4, 6);
  scene.add(fillLight);

  const rimLight = new THREE.DirectionalLight(0xd4ff00, 1.4);
  rimLight.position.set(4, -8, -6);
  scene.add(rimLight);

  const ambientLight = new THREE.AmbientLight(0xcce6f6, 2.2);
  scene.add(ambientLight);

  // 4. Coordinates for 4x3 Grid
  const gridStepX = 1.62;
  const gridStepY = 1.62;
  const gridStartX = 1.55;
  const gridStartY = 1.62;

  const createGlowTexture = () => {
    const c = document.createElement('canvas');
    c.width = 256;
    c.height = 256;
    const ctx = c.getContext('2d');
    if (ctx) {
      const g = ctx.createRadialGradient(128, 128, 0, 128, 128, 128);
      g.addColorStop(0, 'rgba(56, 189, 248, 0.45)');
      g.addColorStop(0.35, 'rgba(14, 165, 233, 0.22)');
      g.addColorStop(0.75, 'rgba(254, 243, 199, 0.12)');
      g.addColorStop(1, 'rgba(255, 255, 255, 0)');
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, 256, 256);
    }
    return new THREE.CanvasTexture(c);
  };

  const backGlow = new THREE.Sprite(
    new THREE.SpriteMaterial({
      map: createGlowTexture(),
      transparent: true,
      opacity: 0.85,
      blending: THREE.AdditiveBlending
    })
  );
  backGlow.position.set(2.0, 0.0, -3.5);
  backGlow.scale.set(18, 18, 1);
  scene.add(backGlow);

  // 5. Track A: Centered Saturn Orbital System
  const saturnRightPivot = new THREE.Group();
  saturnRightPivot.position.set(0.0, 0.0, -0.5);
  saturnRightPivot.rotation.x = Math.PI * 0.30;
  saturnRightPivot.rotation.z = -Math.PI * 0.16;
  saturnRightPivot.rotation.y = 0.0;
  saturnRightPivot.updateMatrixWorld(true);
  scene.add(saturnRightPivot);

  const createSaturnRingLine = (r, segments = 80) => {
    const verts = [];
    for (let i = 0; i <= segments; i++) {
      const theta = (i / segments) * Math.PI * 2;
      verts.push(Math.cos(theta) * r, 0, Math.sin(theta) * r);
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.Float32BufferAttribute(verts, 3));
    return geo;
  };

  const saturnRightRingMat = new THREE.LineBasicMaterial({
    color: 0xd4ff00,
    transparent: true,
    opacity: 0.0,
    visible: false,
    blending: THREE.AdditiveBlending
  });
  const saturnRightLine1 = new THREE.Line(createSaturnRingLine(3.4), saturnRightRingMat);
  const saturnRightLine2 = new THREE.Line(createSaturnRingLine(4.0), saturnRightRingMat);
  const saturnRightLine3 = new THREE.Line(createSaturnRingLine(4.6), saturnRightRingMat);
  saturnRightLine1.visible = false;
  saturnRightLine2.visible = false;
  saturnRightLine3.visible = false;
  saturnRightPivot.add(saturnRightLine1, saturnRightLine2, saturnRightLine3);

  // Track B: Saturn Left Orbital System
  const saturnLeftPivot = new THREE.Group();
  saturnLeftPivot.position.set(-3.9, 0.0, -0.6);
  saturnLeftPivot.rotation.x = Math.PI * 0.32;
  saturnLeftPivot.rotation.z = Math.PI * 0.20;
  saturnLeftPivot.rotation.y = -Math.PI * 0.10;
  saturnLeftPivot.updateMatrixWorld(true);
  scene.add(saturnLeftPivot);

  const saturnLeftRingMat = new THREE.LineBasicMaterial({
    color: 0x0b132b,
    transparent: true,
    opacity: 0.0,
    visible: false,
    blending: THREE.AdditiveBlending
  });
  const saturnLeftLine1 = new THREE.Line(createSaturnRingLine(3.4), saturnLeftRingMat);
  const saturnLeftLine2 = new THREE.Line(createSaturnRingLine(4.0), saturnLeftRingMat);
  const saturnLeftLine3 = new THREE.Line(createSaturnRingLine(4.6), saturnLeftRingMat);
  saturnLeftLine1.visible = false;
  saturnLeftLine2.visible = false;
  saturnLeftLine3.visible = false;
  saturnLeftPivot.add(saturnLeftLine1, saturnLeftLine2, saturnLeftLine3);

  // 6. Track C: 3D Infinity Loop Track
  let currentInfWidth = 7.4;
  let currentInfHeight = 2.6;
  let currentInfDepth = 2.2;

  const infPivot = new THREE.Group();
  infPivot.position.set(0.0, 0.0, -0.4);
  infPivot.rotation.x = 0.12;
  infPivot.rotation.y = 0.0;
  infPivot.rotation.z = -0.04;
  infPivot.updateMatrixWorld(true);
  scene.add(infPivot);

  const createInfinityLine = (segments = 160) => {
    const verts = [];
    for (let i = 0; i <= segments; i++) {
      const t = (i / segments) * Math.PI * 2;
      verts.push(Math.sin(t), Math.sin(2 * t), Math.cos(t));
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.Float32BufferAttribute(verts, 3));
    return geo;
  };

  const infRingMat = new THREE.LineBasicMaterial({
    color: 0x0b132b,
    transparent: true,
    opacity: 0.0,
    visible: false,
    blending: THREE.AdditiveBlending
  });
  const infLineMesh = new THREE.Line(createInfinityLine(160), infRingMat);
  infLineMesh.visible = false;
  infLineMesh.scale.set(currentInfWidth, currentInfHeight, currentInfDepth);
  infPivot.add(infLineMesh);

  // 7. High-Contrast 2D Canvas Texture Generator
  const createCardTexture = (title, sub, iconType, numIndex) => {
    const c = document.createElement('canvas');
    c.width = 512;
    c.height = 512;
    const ctx = c.getContext('2d');
    if (!ctx) return new THREE.Texture();

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.16)';
    ctx.lineWidth = 3;
    if (ctx.strokeRoundRect) {
      ctx.strokeRoundRect(16, 16, 480, 480, 26);
    } else {
      ctx.strokeRect(16, 16, 480, 480);
    }

    ctx.font = '700 16px "JetBrains Mono", monospace';
    ctx.fillStyle = 'rgba(255, 255, 255, 0.72)';
    ctx.textAlign = 'center';
    ctx.fillText(`SYS // ${numIndex}`, 256, 52);

    ctx.save();
    ctx.translate(256, 195);
    ctx.strokeStyle = '#ffffff';
    ctx.fillStyle = '#ffffff';
    ctx.lineWidth = 14;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';

    if (iconType === 'cube') {
      const r = 78;
      const h = 70;
      ctx.beginPath();
      ctx.moveTo(0, -r); ctx.lineTo(r * 0.866, -r * 0.5); ctx.lineTo(0, 0); ctx.lineTo(-r * 0.866, -r * 0.5);
      ctx.closePath(); ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(-r * 0.866, -r * 0.5); ctx.lineTo(0, 0); ctx.lineTo(0, h); ctx.lineTo(-r * 0.866, h - r * 0.5);
      ctx.closePath(); ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(0, 0); ctx.lineTo(r * 0.866, -r * 0.5); ctx.lineTo(r * 0.866, h - r * 0.5); ctx.lineTo(0, h);
      ctx.closePath(); ctx.stroke();
      ctx.beginPath(); ctx.arc(0, h * 0.22, 9, 0, Math.PI * 2); ctx.fill();
    } else if (iconType === 'sparkle') {
      ctx.beginPath();
      ctx.moveTo(0, -68);
      ctx.quadraticCurveTo(0, 0, 68, 0);
      ctx.quadraticCurveTo(0, 0, 0, 68);
      ctx.quadraticCurveTo(0, 0, -68, 0);
      ctx.quadraticCurveTo(0, 0, 0, -68);
      ctx.fill();
    } else if (iconType === 'cursor') {
      ctx.lineWidth = 12;
      ctx.beginPath();
      ctx.moveTo(-42, -56);
      ctx.lineTo(-42, 42);
      ctx.lineTo(-18, 18);
      ctx.lineTo(24, 60);
      ctx.lineTo(46, 44);
      ctx.lineTo(6, 2);
      ctx.lineTo(42, -6);
      ctx.closePath();
      ctx.stroke();
    } else if (iconType === 'soundwave') {
      ctx.lineWidth = 12;
      const heights = [32, 64, 88, 64, 32];
      const xs = [-52, -26, 0, 26, 52];
      for (let i = 0; i < 5; i++) {
        ctx.beginPath();
        ctx.moveTo(xs[i], -heights[i] / 2);
        ctx.lineTo(xs[i], heights[i] / 2);
        ctx.stroke();
      }
    } else if (iconType === 'code') {
      ctx.lineWidth = 13;
      ctx.beginPath(); ctx.moveTo(-28, -44); ctx.lineTo(-64, 0); ctx.lineTo(-28, 44); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(12, -54); ctx.lineTo(-12, 54); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(28, -44); ctx.lineTo(64, 0); ctx.lineTo(28, 44); ctx.stroke();
    } else if (iconType === 'layers') {
      ctx.lineWidth = 11;
      const drawLayer = (cy) => {
        ctx.beginPath();
        ctx.moveTo(0, cy - 24);
        ctx.lineTo(62, cy);
        ctx.lineTo(0, cy + 24);
        ctx.lineTo(-62, cy);
        ctx.closePath();
        ctx.stroke();
      };
      drawLayer(-32);
      drawLayer(0);
      drawLayer(32);
    } else if (iconType === 'barchart') {
      ctx.lineWidth = 11;
      ctx.beginPath(); ctx.moveTo(-60, 48); ctx.lineTo(60, 48); ctx.stroke();
      const bHeights = [28, 48, 70, 92];
      const bXs = [-40, -14, 14, 40];
      for (let i = 0; i < 4; i++) {
        ctx.beginPath();
        ctx.moveTo(bXs[i], 48);
        ctx.lineTo(bXs[i], 48 - bHeights[i]);
        ctx.stroke();
      }
    } else if (iconType === 'arrowup') {
      ctx.lineWidth = 14;
      ctx.beginPath();
      ctx.moveTo(-44, 44);
      ctx.lineTo(44, -44);
      ctx.stroke();
      ctx.beginPath();
      ctx.moveTo(44, 12);
      ctx.lineTo(44, -44);
      ctx.lineTo(-12, -44);
      ctx.stroke();
    } else if (iconType === 'chat') {
      ctx.lineWidth = 12;
      ctx.beginPath();
      ctx.moveTo(-54, -42);
      ctx.lineTo(54, -42);
      ctx.lineTo(54, 26);
      ctx.lineTo(14, 26);
      ctx.lineTo(-14, 52);
      ctx.lineTo(-14, 26);
      ctx.lineTo(-54, 26);
      ctx.closePath();
      ctx.stroke();
      ctx.fillStyle = '#ffffff';
      [-24, 0, 24].forEach(px => {
        ctx.beginPath(); ctx.arc(px, -8, 6, 0, Math.PI * 2); ctx.fill();
      });
    } else if (iconType === 'eye') {
      ctx.lineWidth = 13;
      ctx.beginPath();
      ctx.arc(0, 18, 56, Math.PI * 1.15, Math.PI * 1.85);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(0, 18, 26, Math.PI * 1.15, Math.PI * 1.85);
      ctx.stroke();
      ctx.beginPath(); ctx.arc(0, 2, 10, 0, Math.PI * 2); ctx.fill();
    } else if (iconType === 'modular') {
      const drawTile = (x, y, sz) => {
        ctx.lineWidth = 11;
        ctx.strokeStyle = '#ffffff';
        if (ctx.strokeRoundRect) ctx.strokeRoundRect(x - sz / 2, y - sz / 2, sz, sz, 10);
        else ctx.strokeRect(x - sz / 2, y - sz / 2, sz, sz);
      };
      const s = 48;
      drawTile(-38, -38, s);
      drawTile(38, -38, s);
      drawTile(-38, 38, s);
      ctx.lineWidth = 13;
      ctx.beginPath();
      ctx.moveTo(38 - 18, 38); ctx.lineTo(38 + 18, 38);
      ctx.moveTo(38, 38 - 18); ctx.lineTo(38, 38 + 18);
      ctx.stroke();
    } else if (iconType === 'network') {
      const n1 = { x: 0, y: -58 };
      const n2 = { x: -58, y: 44 };
      const n3 = { x: 58, y: 44 };
      ctx.lineWidth = 13;
      ctx.beginPath();
      ctx.moveTo(n1.x, n1.y); ctx.lineTo(n2.x, n2.y);
      ctx.moveTo(n2.x, n2.y); ctx.lineTo(n3.x, n3.y);
      ctx.moveTo(n3.x, n3.y); ctx.lineTo(n1.x, n1.y);
      ctx.stroke();
      [n1, n2, n3].forEach(pt => {
        ctx.fillStyle = '#2563eb';
        ctx.beginPath(); ctx.arc(pt.x, pt.y, 22, 0, Math.PI * 2); ctx.fill();
        ctx.strokeStyle = '#ffffff'; ctx.lineWidth = 8; ctx.stroke();
        ctx.fillStyle = '#ffffff';
        ctx.beginPath(); ctx.arc(pt.x, pt.y, 7, 0, Math.PI * 2); ctx.fill();
      });
    }
    ctx.restore();

    ctx.textAlign = 'center';
    ctx.fillStyle = 'rgba(11, 19, 43, 0.94)';
    if (ctx.roundRect) ctx.roundRect(40, 345, 432, 115, 12);
    else ctx.fillRect(40, 345, 432, 115);
    ctx.fill();

    ctx.fillStyle = '#ffffff';
    ctx.font = '800 27px "Inter", -apple-system, sans-serif';
    ctx.fillText(title, 256, 392);

    ctx.fillStyle = '#d4ff00';
    ctx.font = '700 15px "JetBrains Mono", monospace';
    ctx.fillText(sub, 256, 428);

    const tex = new THREE.CanvasTexture(c);
    tex.anisotropy = 4;
    return tex;
  };

  // 8. 12 Tech-Stack Card Definitions
  const cardDefs = [
    { title: 'TENSORFLOW', sub: 'KERAS · DEEP LEARNING', icon: 'cube', tag: '01' },
    { title: 'GENERATIVE AI', sub: 'COMFYUI · DIFFUSION', icon: 'sparkle', tag: '02' },
    { title: 'FRONTEND UX', sub: 'INTERACTIVE · WEB', icon: 'cursor', tag: '03' },
    { title: 'TIME-SERIES ML', sub: 'LSTM · FORECASTING', icon: 'soundwave', tag: '04' },
    { title: 'SOFTWARE ENG', sub: 'FULL-STACK · CODE', icon: 'code', tag: '05' },
    { title: 'SYSTEM ARCH', sub: 'DISTRIBUTED · SCALE', icon: 'layers', tag: '06' },
    { title: 'DATA SCIENCE', sub: 'ANALYTICS · STATS', icon: 'barchart', tag: '07' },
    { title: 'API GATEWAY', sub: 'REST · FASTAPI · META', icon: 'arrowup', tag: '08' },
    { title: 'NLP & AGENTS', sub: 'DIFY · PROMPT · LLM', icon: 'chat', tag: '09' },
    { title: 'COMPUTER VISION', sub: 'YOLO · OPENCV · DETECT', icon: 'eye', tag: '10' },
    { title: 'MODULAR IOT', sub: 'ESP32 · SENSORS · ADC', icon: 'modular', tag: '11' },
    { title: 'GRAPH & NETWORK', sub: 'MQTT · NODES · BMKG', icon: 'network', tag: '12' }
  ];

  const cardSize = 1.35;
  const cardDepth = 0.22;
  const cardGeo = new RoundedBoxGeometry(cardSize, cardSize, cardDepth, 5, 0.16);
  const labelGeo = new THREE.PlaneGeometry(cardSize, cardSize);

  const cardsGroup = new THREE.Group();
  scene.add(cardsGroup);

  const cardItems = [];
  const interactiveMeshes = [];
  const meshToCardMap = new Map();

  cardDefs.forEach((def, i) => {
    const cardContainer = new THREE.Group();
    const col = i % 4;
    const row = Math.floor(i / 4);
    const neatX = gridStartX + col * gridStepX;
    const neatY = gridStartY - row * gridStepY;
    const neatZ = 0.2 - col * 0.18 - row * 0.08;
    const neatPos = new THREE.Vector3(neatX, neatY, neatZ);
    const neatRot = new THREE.Euler(0.0, -0.28, 0.0);

    cardContainer.position.copy(neatPos);
    cardContainer.rotation.copy(neatRot);

    const boxMat = new THREE.MeshPhysicalMaterial({
      color: 0x0b132b,
      roughness: 0.16,
      metalness: 0.12,
      clearcoat: 1.0,
      clearcoatRoughness: 0.08,
      reflectivity: 0.95,
      emissive: new THREE.Color(0x050a16),
      emissiveIntensity: 0.25
    });

    const boxMesh = new THREE.Mesh(cardGeo, boxMat);
    boxMesh.userData = { title: def.title };
    cardContainer.add(boxMesh);
    interactiveMeshes.push(boxMesh);

    const labelMat = new THREE.MeshBasicMaterial({
      map: createCardTexture(def.title, def.sub, def.icon, def.tag),
      transparent: true,
      opacity: 0.98,
      depthWrite: false
    });
    const labelMesh = new THREE.Mesh(labelGeo, labelMat);
    labelMesh.position.z = cardDepth / 2 + 0.003;
    cardContainer.add(labelMesh);

    cardsGroup.add(cardContainer);

    const item = {
      group: cardContainer,
      boxMesh,
      def,
      index: i,
      neatPos,
      neatRot,
      hoverFactor: 0,
      impulseVel: new THREE.Vector3(),
      impulseRot: new THREE.Vector3(),
      springOffset: new THREE.Vector3()
    };

    cardItems.push(item);
    meshToCardMap.set(boxMesh, item);
  });

  // 9. Raycaster Interaction & Pointer Tracking
  const raycaster = new THREE.Raycaster();
  const mouseCoord = new THREE.Vector2(-999, -999);
  let hoveredItem = null;

  let targetMouseX = 0;
  let targetMouseY = 0;
  let curMouseX = 0;
  let curMouseY = 0;
  let targetScrollProgress = 0;
  let currentScrollProgress = 0;

  window.addEventListener('pointermove', (e) => {
    mouseCoord.x = (e.clientX / window.innerWidth) * 2 - 1;
    mouseCoord.y = -(e.clientY / window.innerHeight) * 2 + 1;
    targetMouseX = mouseCoord.x;
    targetMouseY = mouseCoord.y;
  }, { passive: true });

  window.addEventListener('pointerdown', () => {
    if (hoveredItem) {
      hoveredItem.impulseRot.x += (Math.random() - 0.5) * 0.45;
      hoveredItem.impulseRot.y += (Math.random() - 0.5) * 0.75;
      hoveredItem.impulseRot.z += (Math.random() - 0.5) * 0.35;
      hoveredItem.impulseVel.z += 0.85;
    }
  }, { passive: true });

  const updateScroll = () => {
    const scrollY = window.scrollY || window.pageYOffset || document.documentElement.scrollTop || 0;
    const maxScroll = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    targetScrollProgress = Math.min(1, Math.max(0, scrollY / maxScroll));
  };
  window.addEventListener('scroll', updateScroll, { passive: true });
  updateScroll();

  const onResize = () => {
    const w = window.innerWidth;
    const h = window.innerHeight;
    camera.aspect = w / h;

    if (w < 768) {
      camera.position.z = 12.8;
      cardsGroup.scale.setScalar(0.68);
      cardsGroup.position.x = -0.8;
      saturnRightPivot.position.set(0.0, 0.0, -0.5);
      saturnLeftPivot.position.set(-1.8, 0.0, -0.6);
      infPivot.position.set(0.0, 0.0, -0.4);
      currentInfWidth = 4.2;
      currentInfHeight = 1.8;
      currentInfDepth = 1.5;
    } else if (w < 1024) {
      camera.position.z = 10.6;
      cardsGroup.scale.setScalar(0.84);
      cardsGroup.position.x = 0;
      saturnRightPivot.position.set(0.0, 0.0, -0.5);
      saturnLeftPivot.position.set(-3.4, 0.0, -0.6);
      infPivot.position.set(0.0, 0.0, -0.4);
      currentInfWidth = 6.2;
      currentInfHeight = 2.2;
      currentInfDepth = 1.8;
    } else {
      camera.position.z = 9.4;
      cardsGroup.scale.setScalar(1.0);
      cardsGroup.position.x = 0;
      saturnRightPivot.position.set(0.0, 0.0, -0.5);
      saturnLeftPivot.position.set(-3.9, 0.0, -0.6);
      infPivot.position.set(0.0, 0.0, -0.4);
      currentInfWidth = 7.6;
      currentInfHeight = 2.6;
      currentInfDepth = 2.2;
    }

    infLineMesh.scale.set(currentInfWidth, currentInfHeight, currentInfDepth);
    saturnRightPivot.updateMatrixWorld(true);
    saturnLeftPivot.updateMatrixWorld(true);
    infPivot.updateMatrixWorld(true);

    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  };
  window.addEventListener('resize', onResize);
  onResize();

  const posA = new THREE.Vector3();
  const posB = new THREE.Vector3();
  const rotA = new THREE.Euler();
  const rotB = new THREE.Euler();
  const tempLocalPos = new THREE.Vector3();
  const ringRadius = 4.0;

  const evalCardState = (stateType, item, angle, outPos, outRot) => {
    if (stateType === 'grid') {
      outPos.copy(item.neatPos);
      outRot.copy(item.neatRot);
    } else if (stateType === 'saturn') {
      tempLocalPos.set(
        Math.cos(angle) * ringRadius,
        Math.sin(angle * 2) * 0.08,
        Math.sin(angle) * ringRadius
      );
      outPos.copy(tempLocalPos).applyMatrix4(saturnRightPivot.matrixWorld);
      const tangent = angle + Math.PI / 2;
      outRot.set(
        saturnRightPivot.rotation.x * 0.65,
        saturnRightPivot.rotation.y - tangent * 0.45,
        saturnRightPivot.rotation.z
      );
    } else if (stateType === 'helix') {
      const i = item.index;
      const strand = i % 2;
      const rank = Math.floor(i / 2);
      const normRank = (rank / 5) - 0.5;
      const strandPhase = strand * Math.PI;
      const helixRadius = 3.65;
      const helixHeight = 5.8;
      const theta = normRank * Math.PI * 2.2 + angle * 0.85 + strandPhase;

      outPos.set(
        Math.cos(theta) * helixRadius,
        normRank * helixHeight,
        Math.sin(theta) * (helixRadius * 0.65) - 0.35
      );
      outRot.set(
        0.16 * Math.cos(theta),
        -theta + Math.PI * 0.5,
        0.12 * Math.sin(theta)
      );
    } else if (stateType === 'sphere') {
      const i = item.index;
      const total = 12;
      const normY = 1.0 - (i / (total - 1)) * 2.0;
      const circleRadius = Math.sqrt(Math.max(0, 1.0 - normY * normY));
      const goldenAngle = 2.39996323;
      const phi = i * goldenAngle + angle * 0.72;
      const sphereR = 3.85;

      const sx = Math.cos(phi) * circleRadius * sphereR;
      const sy = normY * (sphereR * 0.92);
      const sz = Math.sin(phi) * circleRadius * (sphereR * 0.75) - 0.25;

      outPos.set(sx, sy, sz);
      const yaw = Math.atan2(sx, sz);
      const pitch = -Math.atan2(sy, Math.sqrt(sx * sx + sz * sz)) * 0.65;
      outRot.set(pitch, yaw, 0.12 * Math.sin(phi));
    } else if (stateType === 'wave') {
      const i = item.index;
      const u = (i / 11) - 0.5;
      const waveSpanX = 9.4;
      const wx = u * waveSpanX;
      const wavePhase = u * Math.PI * 2.8 + angle * 0.75;
      const wy = Math.sin(wavePhase) * 1.6 + Math.cos(u * Math.PI * 1.2) * 0.4;
      const wz = Math.cos(wavePhase * 0.85) * 1.85 - 0.5;

      outPos.set(wx, wy, wz);
      const slope = Math.cos(wavePhase) * 0.45;
      outRot.set(-0.25 * Math.sin(wavePhase), 0.28 * Math.cos(u * Math.PI), slope);
    } else if (stateType === 'cascade') {
      const i = item.index;
      const u = (i / 11) - 0.5;
      const alpha = u * Math.PI * 1.35 + angle * 0.62;
      const cx = Math.sin(alpha) * 4.2 + u * 2.4;
      const cy = -u * 4.4 + Math.cos(alpha * 1.5) * 0.35;
      const cz = -Math.cos(alpha) * 2.6 - u * 1.4 + 0.3;

      outPos.set(cx, cy, cz);
      outRot.set(0.22, -u * 0.95 + 0.22 * Math.sin(alpha), -0.16 * Math.cos(alpha));
    } else if (stateType === 'vortex') {
      const i = item.index;
      const s = (i + 1) / 12;
      const spiralR = 1.35 + s * 3.4;
      const theta = s * Math.PI * 3.2 + angle * 0.85;
      const lx = Math.cos(theta) * spiralR;
      const ly = Math.sin(theta) * (spiralR * 0.32);
      const lz = Math.sin(theta) * (spiralR * 0.82);

      const vx = lx;
      const vy = ly * Math.cos(0.35) - lz * Math.sin(0.35);
      const vz = ly * Math.sin(0.35) + lz * Math.cos(0.35) - 0.55;

      outPos.set(vx, vy, vz);
      outRot.set(0.32, -theta * 0.72 + Math.PI * 0.5, -0.18 * Math.cos(theta));
    }
  };

  const smootherstep = (edge0, edge1, x) => {
    const t = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
    return t * t * t * (t * (t * 6 - 15) + 10);
  };

  const animate = () => {
    requestAnimationFrame(animate);

    curMouseX += (targetMouseX - curMouseX) * 0.055;
    curMouseY += (targetMouseY - curMouseY) * 0.055;
    currentScrollProgress += (targetScrollProgress - currentScrollProgress) * 0.075;
    const p = currentScrollProgress;

    raycaster.setFromCamera(mouseCoord, camera);
    const intersects = raycaster.intersectObjects(interactiveMeshes, false);

    let currentHit = null;
    if (intersects.length > 0) {
      const item = meshToCardMap.get(intersects[0].object);
      if (item) currentHit = item;
    }

    if (currentHit !== hoveredItem) {
      if (currentHit) {
        window.dispatchEvent(new CustomEvent('techcard-hover', { detail: { title: currentHit.def.title } }));
      } else {
        window.dispatchEvent(new CustomEvent('techcard-leave'));
      }
      hoveredItem = currentHit;
    }

    const orbitalSpeed = p * (Math.PI * 10.0);

    let stateA = 'grid';
    let stateB = 'grid';
    let t = 0;

    if (p <= 0.04) {
      stateA = 'grid'; stateB = 'grid'; t = 0;
    } else if (p < 0.12) {
      stateA = 'grid'; stateB = 'saturn'; t = smootherstep(0.04, 0.12, p);
    } else if (p <= 0.20) {
      stateA = 'saturn'; stateB = 'saturn'; t = 0;
    } else if (p < 0.28) {
      stateA = 'saturn'; stateB = 'sphere'; t = smootherstep(0.20, 0.28, p);
    } else if (p <= 0.46) {
      stateA = 'sphere'; stateB = 'sphere'; t = 0;
    } else if (p < 0.54) {
      stateA = 'sphere'; stateB = 'helix'; t = smootherstep(0.46, 0.54, p);
    } else if (p <= 0.65) {
      stateA = 'helix'; stateB = 'helix'; t = 0;
    } else if (p < 0.72) {
      stateA = 'helix'; stateB = 'wave'; t = smootherstep(0.65, 0.72, p);
    } else if (p <= 0.79) {
      stateA = 'wave'; stateB = 'wave'; t = 0;
    } else if (p < 0.85) {
      stateA = 'wave'; stateB = 'cascade'; t = smootherstep(0.79, 0.85, p);
    } else if (p <= 0.90) {
      stateA = 'cascade'; stateB = 'cascade'; t = 0;
    } else if (p < 0.94) {
      stateA = 'cascade'; stateB = 'vortex'; t = smootherstep(0.90, 0.94, p);
    } else if (p <= 0.97) {
      stateA = 'vortex'; stateB = 'vortex'; t = 0;
    } else if (p < 0.985) {
      stateA = 'vortex'; stateB = 'grid'; t = smootherstep(0.97, 0.985, p);
    } else {
      stateA = 'grid'; stateB = 'grid'; t = 0;
    }

    saturnRightRingMat.opacity = 0.0;
    saturnLeftRingMat.opacity = 0.0;
    infRingMat.opacity = 0.0;

    cardItems.forEach((item) => {
      const i = item.index;
      const grp = item.group;

      const isHovered = (item === hoveredItem);
      const targetHover = isHovered ? 1.0 : 0.0;
      item.hoverFactor += (targetHover - item.hoverFactor) * (isHovered ? 0.14 : 0.08);

      item.impulseVel.multiplyScalar(0.91);
      item.impulseRot.multiplyScalar(0.91);
      item.springOffset.add(item.impulseVel);
      item.springOffset.multiplyScalar(0.87);

      item.boxMesh.material.emissiveIntensity = 0.5 * item.hoverFactor;

      const cardAngle = (i / 12) * Math.PI * 2 + orbitalSpeed;
      evalCardState(stateA, item, cardAngle, posA, rotA);

      let finalPosX = posA.x;
      let finalPosY = posA.y;
      let finalPosZ = posA.z;
      let finalRotX = rotA.x;
      let finalRotY = rotA.y;
      let finalRotZ = rotA.z;

      if (t > 0 && stateA !== stateB) {
        evalCardState(stateB, item, cardAngle, posB, rotB);
        finalPosX = THREE.MathUtils.lerp(posA.x, posB.x, t);
        finalPosY = THREE.MathUtils.lerp(posA.y, posB.y, t);
        finalPosZ = THREE.MathUtils.lerp(posA.z, posB.z, t);

        const diffX = Math.atan2(Math.sin(rotB.x - rotA.x), Math.cos(rotB.x - rotA.x));
        const diffY = Math.atan2(Math.sin(rotB.y - rotA.y), Math.cos(rotB.y - rotA.y));
        const diffZ = Math.atan2(Math.sin(rotB.z - rotA.z), Math.cos(rotB.z - rotA.z));

        finalRotX = rotA.x + diffX * t;
        finalRotY = rotA.y + diffY * t;
        finalRotZ = rotA.z + diffZ * t;
      }

      const px = finalPosX + curMouseX * 0.22 + item.springOffset.x;
      const py = finalPosY + curMouseY * 0.16 + item.springOffset.y;
      const pz = finalPosZ + item.hoverFactor * 0.75 + item.springOffset.z;

      const rx = finalRotX + (curMouseY * 0.10) + (mouseCoord.y * 0.14) * item.hoverFactor + item.impulseRot.x;
      const ry = finalRotY - (curMouseX * 0.14) + (-mouseCoord.x * 0.18) * item.hoverFactor + item.impulseRot.y;
      const rz = finalRotZ + item.impulseRot.z;

      grp.position.set(px, py, pz);
      grp.rotation.set(rx, ry, rz);
      grp.scale.setScalar(1.0 + item.hoverFactor * 0.14);
    });

    camera.position.x = curMouseX * 0.35;
    camera.position.y = curMouseY * 0.20;

    renderer.render(scene, camera);
  };

  animate();
}

function initLenisScroll() {
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (prefersReducedMotion) return;

  try {
    const lenis = new Lenis({
      duration: 1.2,
      easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
      orientation: 'vertical',
      gestureOrientation: 'vertical',
      smoothWheel: true,
      touchMultiplier: 1.5
    });

    lenis.on('scroll', () => {
      if (typeof window.__myProfileParallaxScroll === 'function') {
        window.__myProfileParallaxScroll();
      }
    });

    function raf(time) {
      lenis.raf(time);
      if (typeof window.__myProfileParallaxFrame === 'function') {
        window.__myProfileParallaxFrame();
      }
      requestAnimationFrame(raf);
    }
    requestAnimationFrame(raf);

    // Delegated smooth scrolling for anchor links (#projects, #skills, etc.)
    document.addEventListener('click', (e) => {
      const target = e.target;
      if (!target || typeof target.closest !== 'function') return;
      const anchor = target.closest('a[href^="#"]');
      if (!anchor) return;
      const targetId = anchor.getAttribute('href');
      if (targetId && targetId !== '#') {
        const targetElement = document.querySelector(targetId);
        if (targetElement) {
          e.preventDefault();
          lenis.scrollTo(targetElement, { offset: -70 });
        }
      }
    });
  } catch (e) {
    console.warn('Lenis smooth scroll initialized with fallback.', e);
    window.addEventListener('scroll', () => {
      if (typeof window.__myProfileParallaxScroll === 'function') {
        window.__myProfileParallaxScroll();
      }
    }, { passive: true });
  }
}

window.__myProfileInitSpace = function () {
  if (window.__myProfileSpaceInitialized) return;
  window.__myProfileSpaceInitialized = true;
  initThreeSpace();
  initLenisScroll();
};
