
# VersionBackupInfo


## Properties

Name | Type
------------ | -------------
`created_at` | string
`expires_at` | string
`from_version` | string
`id` | string
`in_progress` | boolean
`roles` | Array&lt;string&gt;
`size_bytes` | number
`to_version` | string
`version` | string

## Example

```typescript
import type { VersionBackupInfo } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "expires_at": null,
  "from_version": null,
  "id": null,
  "in_progress": null,
  "roles": null,
  "size_bytes": null,
  "to_version": null,
  "version": null,
} satisfies VersionBackupInfo

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as VersionBackupInfo
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


