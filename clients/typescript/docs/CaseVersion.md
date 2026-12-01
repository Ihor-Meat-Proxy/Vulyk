
# CaseVersion


## Properties

Name | Type
------------ | -------------
`case_id` | string
`change_summary` | string
`created_at` | Date
`id` | string
`snapshot` | any
`version` | number

## Example

```typescript
import type { CaseVersion } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_id": null,
  "change_summary": null,
  "created_at": null,
  "id": null,
  "snapshot": null,
  "version": null,
} satisfies CaseVersion

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CaseVersion
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


