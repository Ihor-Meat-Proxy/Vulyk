
# ContentProjectBundle


## Properties

Name | Type
------------ | -------------
`attachments` | [Array&lt;ContentAttachmentMeta&gt;](ContentAttachmentMeta.md)
`case_folders` | [Array&lt;ContentFolderNode&gt;](ContentFolderNode.md)
`cases` | [Array&lt;ContentCase&gt;](ContentCase.md)
`custom_fields` | [Array&lt;ContentCustomFieldDef&gt;](ContentCustomFieldDef.md)
`option_lists` | [Array&lt;ContentOptionList&gt;](ContentOptionList.md)
`project` | [ContentArchiveProject](ContentArchiveProject.md)
`requirement_folders` | [Array&lt;ContentFolderNode&gt;](ContentFolderNode.md)
`requirements` | [Array&lt;ContentRequirement&gt;](ContentRequirement.md)
`tags` | [Array&lt;ContentTag&gt;](ContentTag.md)
`tombstones` | [Array&lt;ContentTombstone&gt;](ContentTombstone.md)

## Example

```typescript
import type { ContentProjectBundle } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attachments": null,
  "case_folders": null,
  "cases": null,
  "custom_fields": null,
  "option_lists": null,
  "project": null,
  "requirement_folders": null,
  "requirements": null,
  "tags": null,
  "tombstones": null,
} satisfies ContentProjectBundle

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentProjectBundle
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


