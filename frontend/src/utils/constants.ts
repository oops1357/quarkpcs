export const FILE_TYPE_ICONS: Record<string, string> = {
  image: 'Picture',
  video: 'VideoCamera',
  audio: 'Headset',
  pdf: 'Document',
  doc: 'Document',
  docx: 'Document',
  xls: 'Document',
  xlsx: 'Document',
  ppt: 'Document',
  pptx: 'Document',
  zip: 'FolderOpened',
  rar: 'FolderOpened',
  '7z': 'FolderOpened',
  tar: 'FolderOpened',
  gz: 'FolderOpened',
  txt: 'Tickets',
  code: 'Code',
}

export function getFileIcon(name: string, isDir: boolean): string {
  if (isDir) return 'Folder'
  const ext = name.split('.').pop()?.toLowerCase() || ''
  if (['jpg', 'jpeg', 'png', 'gif', 'svg', 'webp', 'bmp'].includes(ext)) return 'Picture'
  if (['mp4', 'avi', 'mkv', 'mov', 'wmv', 'flv'].includes(ext)) return 'VideoCamera'
  if (['mp3', 'wav', 'flac', 'aac', 'ogg'].includes(ext)) return 'Headset'
  if (['pdf'].includes(ext)) return 'Document'
  if (['doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx'].includes(ext)) return 'Document'
  if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext)) return 'FolderOpened'
  if (['js', 'ts', 'py', 'rs', 'go', 'java', 'c', 'cpp', 'h'].includes(ext)) return 'Code'
  return 'Document'
}
