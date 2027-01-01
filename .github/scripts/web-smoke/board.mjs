// A stand-in for a version 3 board in the middle of a print, on the port a page looks for one: its
// socket and the print's picture, by docs/formats/sdcp.md.
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';

const PORT = 3030;
const ID = 'smokeboard';
const TASK = 'smoke-task';

// `cors` is whether the board lets a page read the picture. `asked` counts what it was asked for.
export async function board({ cors }) {
  const asked = { status: 0, picture: 0 };
  const server = createServer((request, response) => {
    if (!request.url.endsWith('.bmp')) return response.writeHead(404).end();
    asked.picture++;
    const headers = { 'Content-Type': 'image/bmp' };
    if (cors) headers['Access-Control-Allow-Origin'] = '*';
    response.writeHead(200, headers).end(picture());
  });
  const sockets = new Set();
  server.on('upgrade', (request, socket) => {
    sockets.add(socket);
    socket.on('close', () => sockets.delete(socket)).on('error', () => {});
    const key = createHash('sha1')
      .update(`${request.headers['sec-websocket-key']}258EAFA5-E914-47DA-95CA-C5AB0DC85B11`)
      .digest('base64');
    socket.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n'
      + `Connection: Upgrade\r\nSec-WebSocket-Accept: ${key}\r\n\r\n`);
    let left = Buffer.alloc(0);
    socket.on('data', (data) => {
      left = Buffer.concat([left, data]);
      for (let read = frame(left); read; read = frame(left)) {
        left = left.subarray(read.length);
        if (read.opcode === 8) return socket.end();
        if (read.opcode === 1) answer(socket, JSON.parse(read.text), asked);
      }
    });
  });
  await new Promise((done, failed) => server.on('error', failed).listen(PORT, '127.0.0.1', done));
  const close = () => {
    for (const socket of sockets) socket.destroy();
    return new Promise((done) => server.close(done));
  };
  return { asked, close };
}

function answer(socket, { Data: { Cmd, RequestID } }, asked) {
  const say = (message) => socket.write(textFrame(JSON.stringify(message)));
  const reply = (data) => say({
    Id: 'smoke', Topic: `sdcp/response/${ID}`,
    Data: { Cmd, RequestID, MainboardID: ID, Data: { Ack: 0, ...data } },
  });
  if (Cmd === 0) {
    asked.status++;
    reply({});
    say({ Topic: `sdcp/status/${ID}`, Status: status(asked.status) });
  } else if (Cmd === 1) {
    reply({});
    say({ Topic: `sdcp/attributes/${ID}`, Attributes: ATTRIBUTES });
  } else if (Cmd === 320) {
    reply({ HistoryData: [TASK] });
  } else if (Cmd === 321) {
    reply({ HistoryDetailList: [{
      TaskId: TASK, TaskName: '/local/smoke.goo', TaskStatus: 0,
      Thumbnail: `http://127.0.0.1:${PORT}/history_image/${TASK}.bmp`,
    }] });
  } else {
    reply({});
  }
}

const ATTRIBUTES = {
  Name: 'Smoke board', MachineName: 'Saturn 4 Ultra', BrandName: 'ELEGOO', MainboardID: ID,
  ProtocolVersion: 'V3.0.0', FirmwareVersion: 'V1.5.2', SupportFileType: ['GOO'],
  Capabilities: ['FILE_TRANSFER', 'PRINT_CONTROL'],
};

function status(layer) {
  return {
    CurrentStatus: [1],
    PrintInfo: {
      Status: 3, CurrentLayer: 400 + layer, TotalLayer: 1000, CurrentTicks: 600_000,
      TotalTicks: 2_400_000, Filename: 'smoke.goo', ErrorNumber: 0, TaskId: TASK,
    },
  };
}

// The first whole frame in `bytes`, unmasked: the window's messages all fit one.
function frame(bytes) {
  if (bytes.length < 6) return null;
  let length = bytes[1] & 127;
  let at = 2;
  if (length === 126) {
    length = bytes.readUInt16BE(2);
    at = 4;
  }
  if (bytes.length < at + 4 + length) return null;
  const mask = bytes.subarray(at, at + 4);
  const body = bytes.subarray(at + 4, at + 4 + length).map((byte, i) => byte ^ mask[i % 4]);
  return { opcode: bytes[0] & 15, text: Buffer.from(body).toString(), length: at + 4 + length };
}

function textFrame(text) {
  const body = Buffer.from(text);
  const head = body.length < 126 ? Buffer.from([0x81, body.length])
    : Buffer.from([0x81, 126, body.length >> 8, body.length & 255]);
  return Buffer.concat([head, body]);
}

// A 40 by 30 bitmap, 32 bits a pixel with the fourth byte zero, as a board writes one.
function picture() {
  const [width, height] = [40, 30];
  const bytes = Buffer.alloc(54 + width * height * 4);
  bytes.write('BM');
  bytes.writeUInt32LE(bytes.length, 2);
  bytes.writeUInt32LE(54, 10);
  bytes.writeUInt32LE(40, 14);
  bytes.writeInt32LE(width, 18);
  bytes.writeInt32LE(height, 22);
  bytes.writeUInt16LE(1, 26);
  bytes.writeUInt16LE(32, 28);
  for (let at = 54; at < bytes.length; at += 4) bytes.writeUInt32LE(0xff40c0, at);
  return bytes;
}
