import { measureMarks } from "./marks";

const marks = measureMarks();
postMessage(marks, { transfer: [marks.buffer] });
